//! Keyboard input sources (Carbon TIS): the enabled EN and RU layouts, the current one,
//! switching, and the `KeyMap` built from their key layout data.

use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFRelease, CFRetain, CFType, CFTypeRef, TCFType};
use core_foundation::data::{CFDataGetBytePtr, CFDataRef};
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::string::{CFString, CFStringRef};
use std::ffi::c_void;
use tabswitcher_core::layout::{KeyMap, Lang};

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn TISCreateInputSourceList(props: CFDictionaryRef, include_all_installed: u8) -> CFArrayRef;
    fn TISCopyCurrentKeyboardInputSource() -> CFTypeRef;
    fn TISGetInputSourceProperty(src: CFTypeRef, key: CFStringRef) -> CFTypeRef;
    fn TISSelectInputSource(src: CFTypeRef) -> i32;
    fn LMGetKbdType() -> u8;
    #[allow(clippy::too_many_arguments)]
    fn UCKeyTranslate(
        layout: *const c_void,
        keycode: u16,
        action: u16,
        modifiers: u32,
        kbd_type: u32,
        options: u32,
        dead_key_state: *mut u32,
        max_len: usize,
        len: *mut usize,
        out: *mut u16,
    ) -> i32;
    static kTISPropertyInputSourceID: CFStringRef;
    static kTISPropertyInputSourceType: CFStringRef;
    static kTISPropertyInputSourceLanguages: CFStringRef;
    static kTISPropertyUnicodeKeyLayoutData: CFStringRef;
    static kTISTypeKeyboardLayout: CFStringRef;
    pub static kTISNotifySelectedKeyboardInputSourceChanged: CFStringRef;
}

unsafe extern "C" {
    static _dispatch_main_q: u8;
    fn dispatch_async_f(queue: *const u8, ctx: *mut c_void, f: extern "C" fn(*mut c_void));
}

/// Runs `f(ctx)` on the main queue. All TIS calls go there except at start: HIToolbox aborts
/// the process when TIS is used from two threads at once (seen on macOS 26).
pub fn main_async(ctx: *mut c_void, f: extern "C" fn(*mut c_void)) {
    // SAFETY: the main queue lives for the process; `f` owns `ctx`.
    unsafe { dispatch_async_f(&raw const _dispatch_main_q, ctx, f) };
}

const UC_KEY_ACTION_DOWN: u16 = 0;
/// `shiftKey >> 8`, the modifier format UCKeyTranslate takes.
const UC_SHIFT: u32 = 0x0200 >> 8;
const UC_NO_DEAD_KEYS: u32 = 1 << 0;
/// Return, Tab, Space: the engine handles them without the key map.
const SKIP: [u16; 3] = [36, 48, 49];

pub struct Source {
    src: CFType,
    pub id: String,
}

/// The EN and RU layouts the app works with, chosen once at start.
pub struct Sources {
    en: Source,
    ru: Source,
}

// SAFETY: TIS input sources are immutable CF objects; CF retain/release is thread-safe.
unsafe impl Send for Sources {}
// SAFETY: see Send; no method mutates the sources.
unsafe impl Sync for Sources {}

fn prop(src: &CFType, key: CFStringRef) -> Option<CFType> {
    // SAFETY: `src` is a live TIS input source; the result follows the Get rule, so it is retained here.
    let p = unsafe { TISGetInputSourceProperty(src.as_CFTypeRef(), key) };
    // SAFETY: non-null CF object owned by the source.
    (!p.is_null()).then(|| unsafe { CFType::wrap_under_get_rule(p) })
}

fn id_of(src: &CFType) -> String {
    // SAFETY: reading a framework constant.
    let key = unsafe { kTISPropertyInputSourceID };
    prop(src, key)
        .and_then(|v| v.downcast::<CFString>())
        .map(|s| s.to_string())
        .unwrap_or_default()
}

fn languages(src: &CFType) -> Vec<String> {
    // SAFETY: reading a framework constant.
    let key = unsafe { kTISPropertyInputSourceLanguages };
    let Some(v) = prop(src, key) else {
        return Vec::new();
    };
    if !v.instance_of::<CFArray<CFType>>() {
        return Vec::new();
    }
    // SAFETY: type checked above; wrap retains.
    let arr: CFArray<CFType> = unsafe { CFArray::wrap_under_get_rule(v.as_CFTypeRef() as _) };
    arr.iter()
        .filter_map(|s| s.downcast::<CFString>().map(|s| s.to_string()))
        .collect()
}

fn current_source() -> Option<CFType> {
    // SAFETY: returns a +1 reference or null.
    let p = unsafe { TISCopyCurrentKeyboardInputSource() };
    // SAFETY: non-null, owned (Create rule).
    (!p.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(p) })
}

/// Enabled keyboard layouts (not input methods).
fn enabled_layouts() -> Vec<CFType> {
    // SAFETY: reading framework constants.
    let (k, v) = unsafe { (kTISPropertyInputSourceType, kTISTypeKeyboardLayout) };
    // SAFETY: constants are valid CFStrings for the process lifetime.
    let filter = unsafe {
        CFDictionary::from_CFType_pairs(&[(
            CFString::wrap_under_get_rule(k),
            CFString::wrap_under_get_rule(v),
        )])
    };
    // SAFETY: valid dictionary; returns a +1 array or null.
    let list = unsafe { TISCreateInputSourceList(filter.as_concrete_TypeRef(), 0) };
    if list.is_null() {
        return Vec::new();
    }
    // SAFETY: non-null, owned (Create rule).
    let list: CFArray<CFType> = unsafe { CFArray::wrap_under_create_rule(list) };
    list.iter().map(|s| s.clone()).collect()
}

impl Sources {
    /// The current layout if it is EN/RU, else ABC/US for EN, else the first enabled one per language.
    pub fn find() -> Result<Sources, String> {
        let layouts: Vec<(CFType, String, Vec<String>)> = enabled_layouts()
            .into_iter()
            .map(|s| {
                let (id, langs) = (id_of(&s), languages(&s));
                (s, id, langs)
            })
            .collect();
        let cur = current_source().map(|s| id_of(&s)).unwrap_or_default();
        let pick = |lang: &str, preferred: &[&str]| {
            let cands: Vec<_> = layouts
                .iter()
                .filter(|(_, _, l)| l.iter().any(|x| x == lang))
                .collect();
            let best = cands
                .iter()
                .find(|(_, id, _)| *id == cur)
                .or_else(|| {
                    preferred
                        .iter()
                        .find_map(|p| cands.iter().find(|(_, id, _)| id == p))
                })
                .or(cands.first());
            best.map(|(s, id, _)| Source {
                src: s.clone(),
                id: id.clone(),
            })
        };
        let en = pick("en", &["com.apple.keylayout.ABC", "com.apple.keylayout.US"]).ok_or(
            "no English keyboard layout enabled (System Settings > Keyboard > Input Sources)",
        )?;
        let ru = pick("ru", &["com.apple.keylayout.Russian"]).ok_or(
            "no Russian keyboard layout enabled (System Settings > Keyboard > Input Sources)",
        )?;
        Ok(Sources { en, ru })
    }

    pub fn get(&self, lang: Lang) -> &Source {
        match lang {
            Lang::En => &self.en,
            Lang::Ru => &self.ru,
        }
    }

    /// Language of the current input source; None if it is neither chosen layout.
    pub fn current(&self) -> Option<Lang> {
        let id = id_of(&current_source()?);
        [Lang::En, Lang::Ru]
            .into_iter()
            .find(|&l| self.get(l).id == id)
    }

    pub fn keymap(&self) -> Result<KeyMap, String> {
        Ok(KeyMap::new(&self.en.rows()?, &self.ru.rows()?))
    }
}

impl Source {
    /// `TISSelectInputSource` on the main queue (TIS expects the main thread).
    pub fn select_async(&self) {
        extern "C" fn run(ctx: *mut c_void) {
            // SAFETY: ctx is the source retained below; released after use.
            unsafe {
                TISSelectInputSource(ctx as CFTypeRef);
                CFRelease(ctx as CFTypeRef);
            }
        }
        let p = self.src.as_CFTypeRef();
        // SAFETY: the extra retain keeps the source alive until `run` releases it on the main queue.
        unsafe { CFRetain(p) };
        main_async(p as *mut c_void, run);
    }

    /// (keycode, unshifted, shifted) for keycodes 0..=50, dead keys ignored.
    pub fn rows(&self) -> Result<Vec<(u16, char, char)>, String> {
        // SAFETY: reading a framework constant.
        let key = unsafe { kTISPropertyUnicodeKeyLayoutData };
        let data =
            prop(&self.src, key).ok_or_else(|| format!("{}: no key layout data", self.id))?;
        // SAFETY: the property is a CFData holding a UCKeyboardLayout; `data` keeps it alive.
        let layout = unsafe { CFDataGetBytePtr(data.as_CFTypeRef() as CFDataRef) } as *const c_void;
        // SAFETY: plain getter.
        let kbd = unsafe { LMGetKbdType() } as u32;
        let tr = |k: u16, mods: u32| {
            let (mut dead, mut len, mut out) = (0u32, 0usize, [0u16; 4]);
            // SAFETY: `layout` is valid while `data` lives; buffers are sized as passed.
            let st = unsafe {
                UCKeyTranslate(
                    layout,
                    k,
                    UC_KEY_ACTION_DOWN,
                    mods,
                    kbd,
                    UC_NO_DEAD_KEYS,
                    &mut dead,
                    out.len(),
                    &mut len,
                    out.as_mut_ptr(),
                )
            };
            let mut it = char::decode_utf16(out[..len.min(out.len())].iter().copied());
            match (st, it.next(), it.next()) {
                (0, Some(Ok(c)), None) if !c.is_control() => Some(c),
                _ => None,
            }
        };
        let rows: Vec<_> = (0..=50)
            .filter(|k| !SKIP.contains(k))
            .filter_map(|k| Some((k, tr(k, 0)?, tr(k, UC_SHIFT)?)))
            .collect();
        if rows.is_empty() {
            return Err(format!("{}: key layout maps no keys", self.id));
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live system: needs ABC/US and Russian/RussianWin enabled. Compares with the core fixtures.
    #[test]
    #[ignore]
    fn keymap_from_system() {
        let s = Sources::find().unwrap();
        for l in [Lang::En, Lang::Ru] {
            let src = s.get(l);
            let rows = src.rows().unwrap();
            let line: Vec<String> = rows.iter().map(|(k, a, b)| format!("{k}={a}{b}")).collect();
            println!("{}: {}", src.id, line.join(" "));
        }
        println!("current: {:?}", s.current());
        let fixture = match s.ru.id.as_str() {
            "com.apple.keylayout.Russian" => KeyMap::us_russian(),
            "com.apple.keylayout.RussianWin" => KeyMap::us_russian_pc(),
            other => panic!("no fixture for {other}"),
        };
        let km = s.keymap().unwrap();
        for l in [Lang::En, Lang::Ru] {
            for k in 0..=50 {
                for shift in [false, true] {
                    assert_eq!(
                        km.char_for(l, k, shift),
                        fixture.char_for(l, k, shift),
                        "{l:?} {k} {shift}"
                    );
                }
            }
        }
    }
}
