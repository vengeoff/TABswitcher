//! Selected text for the selection hotkeys: Accessibility first, else ⌘C with the pasteboard
//! saved and restored. The replacement is typed over the selection.

use crate::inject;
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::event::CGEventFlags;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardTypeString};
use objc2_foundation::{NSArray, NSData, NSString};
use std::thread::sleep;
use std::time::Duration;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateSystemWide() -> CFTypeRef;
    fn AXUIElementCopyAttributeValue(el: CFTypeRef, attr: CFStringRef, out: *mut CFTypeRef) -> i32;
    fn CGEventSourceFlagsState(state: i32) -> u64;
}

const KEY_C: u16 = 8;
const HID_SYSTEM_STATE: i32 = 1;
const TICK: Duration = Duration::from_millis(10);

fn ax_attr(el: &CFType, name: &str) -> Option<CFType> {
    let mut out: CFTypeRef = std::ptr::null();
    let name = CFString::new(name);
    // SAFETY: `el` is an AXUIElement; on success `out` holds a +1 reference.
    let err = unsafe {
        AXUIElementCopyAttributeValue(el.as_CFTypeRef(), name.as_concrete_TypeRef(), &mut out)
    };
    // SAFETY: non-null result owned by us (Copy rule).
    (err == 0 && !out.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(out) })
}

/// `Some("")` when the focused element reports no selection; None when Accessibility cannot tell.
fn ax_selected() -> Option<String> {
    // SAFETY: returns a +1 AXUIElement.
    let sys = unsafe { CFType::wrap_under_create_rule(AXUIElementCreateSystemWide()) };
    let focused = ax_attr(&sys, "AXFocusedUIElement")?;
    let text = ax_attr(&focused, "AXSelectedText")?;
    text.downcast::<CFString>().map(|s| s.to_string())
}

type Saved = Vec<Vec<(Retained<NSString>, Retained<NSData>)>>;

fn save(pb: &NSPasteboard) -> Saved {
    let items = pb.pasteboardItems().map(|a| a.to_vec()).unwrap_or_default();
    items
        .iter()
        .map(|it| {
            it.types()
                .to_vec()
                .into_iter()
                .filter_map(|t| it.dataForType(&t).map(|d| (t, d)))
                .collect()
        })
        .collect()
}

fn restore(pb: &NSPasteboard, saved: Saved) {
    pb.clearContents();
    let items: Vec<_> = saved
        .into_iter()
        .map(|types| {
            let item = NSPasteboardItem::new();
            for (t, d) in types {
                item.setData_forType(&d, &t);
            }
            ProtocolObject::from_retained(item)
        })
        .collect();
    if !items.is_empty() {
        pb.writeObjects(&NSArray::from_retained_slice(&items));
    }
}

/// Waits (up to 1 s) until the user lets go of the hotkey's modifiers, so they do not mix
/// into ⌘C or the typed text.
fn wait_modifiers_released() {
    let mods = CGEventFlags::CGEventFlagCommand
        | CGEventFlags::CGEventFlagControl
        | CGEventFlags::CGEventFlagAlternate
        | CGEventFlags::CGEventFlagShift;
    for _ in 0..100 {
        // SAFETY: plain query of the HID modifier state.
        let held =
            CGEventFlags::from_bits_truncate(unsafe { CGEventSourceFlagsState(HID_SYSTEM_STATE) });
        if !held.intersects(mods) {
            return;
        }
        sleep(TICK);
    }
}

/// Replaces the selection with `f(selected)` by typing it. Without a selection nothing happens.
pub fn replace(f: impl FnOnce(&str) -> String, delay_us: u32) {
    wait_modifiers_released();
    autoreleasepool(|_| {
        let pb = NSPasteboard::generalPasteboard();
        let mut saved = None;
        let text = match ax_selected() {
            Some(t) => t,
            None => {
                let s = save(&pb);
                let n = pb.changeCount();
                inject::post_shortcut(KEY_C, CGEventFlags::CGEventFlagCommand);
                // shortcut: fixed 500 ms for the app to answer ⌘C; slower apps ignore the hotkey.
                if !(0..50).any(|_| {
                    sleep(TICK);
                    pb.changeCount() != n
                }) {
                    return;
                }
                // SAFETY: reading an AppKit constant.
                let ty = unsafe { NSPasteboardTypeString };
                let t = pb.stringForType(ty).map(|s| s.to_string());
                saved = Some(s);
                t.unwrap_or_default()
            }
        };
        if !text.is_empty() {
            let out = f(&text);
            if out != text {
                let mut steps = Vec::new();
                inject::text_steps(&mut steps, &out);
                inject::post(&steps, None, None, delay_us);
            }
        }
        if let Some(s) = saved {
            restore(&pb, s);
        }
    });
}
