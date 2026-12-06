//! Synthetic keyboard input. `plan` turns an engine action into steps (pure, tested);
//! `post` sends them, tagged so the tap ignores them.

use core_graphics::event::{
    CGEvent, CGEventFlags, CGEventTapLocation, CGEventTapProxy, CGKeyCode, EventField,
};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use std::time::Duration;
use tabswitcher_core::layout::{KeyMap, Lang};

/// `EVENT_SOURCE_USER_DATA` of every event we post: "TABS".
pub const TAG: i64 = 0x5441_4253;
const BACKSPACE: u16 = 51;
const TAB: u16 = 48;
const RETURN: u16 = 36;
/// Space, Tab, Return, keypad Enter: reposted as a copy of the original key.
const WHITESPACE: [u16; 4] = [49, 48, 36, 76];
/// UTF-16 units per unicode event; longer strings are truncated by some apps.
const MAX_UNITS: usize = 20;

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    /// A key press (down + up) with no modifiers.
    Key(u16),
    /// A unicode string event (down + up).
    Text(Vec<u16>),
    /// Key-down copy of the triggering event.
    Original,
}

/// Text as unicode events; Tab and newline as real keys so apps treat them as keys.
pub fn text_steps(steps: &mut Vec<Step>, text: &str) {
    let mut buf: Vec<u16> = Vec::new();
    for c in text.chars() {
        let key = match c {
            '\t' => Some(TAB),
            '\n' => Some(RETURN),
            _ => None,
        };
        if (key.is_some() || buf.len() + c.len_utf16() > MAX_UNITS) && !buf.is_empty() {
            steps.push(Step::Text(std::mem::take(&mut buf)));
        }
        match key {
            Some(k) => steps.push(Step::Key(k)),
            None => buf.extend_from_slice(c.encode_utf16(&mut [0; 2])),
        }
    }
    if !buf.is_empty() {
        steps.push(Step::Text(buf));
    }
}

/// Steps for `Action::Replace`. `repost`: the triggering key (keycode, shift, caps); a letter or
/// punctuation key is typed as its char in `layout` (the layout after the switch), so it does not
/// depend on when the system finishes switching.
pub fn plan(
    delete: usize,
    insert: &str,
    repost: Option<(u16, bool, bool)>,
    layout: Lang,
    km: &KeyMap,
) -> Vec<Step> {
    let mut steps: Vec<Step> = (0..delete).map(|_| Step::Key(BACKSPACE)).collect();
    let mut text = insert.to_string();
    let mut original = false;
    if let Some((k, shift, caps)) = repost {
        match km
            .char_for(layout, k, shift)
            .filter(|_| !WHITESPACE.contains(&k))
        {
            Some(c) if c.is_alphabetic() => {
                text.push(km.char_for(layout, k, shift || caps).unwrap_or(c))
            }
            Some(c) => text.push(c),
            None => original = true,
        }
    }
    text_steps(&mut steps, &text);
    if original {
        steps.push(Step::Original);
    }
    steps
}

/// Posts `steps`: through the tap proxy when called from the tap callback (ordered before any
/// queued keystroke), else at the HID level. `original` is the triggering key-down for `Step::Original`.
pub fn post(
    steps: &[Step],
    proxy: Option<CGEventTapProxy>,
    original: Option<&CGEvent>,
    delay_us: u32,
) {
    let Ok(src) = CGEventSource::new(CGEventSourceStateID::Private) else {
        return;
    };
    let send = |keycode: CGKeyCode, down: bool, flags: CGEventFlags, text: Option<&[u16]>| {
        let Ok(ev) = CGEvent::new_keyboard_event(src.clone(), keycode, down) else {
            return;
        };
        ev.set_flags(flags);
        if let Some(t) = text {
            ev.set_string_from_utf16_unchecked(t);
        }
        ev.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, TAG);
        match proxy {
            Some(p) => ev.post_from_tap(p),
            None => ev.post(CGEventTapLocation::HID),
        }
    };
    let none = CGEventFlags::CGEventFlagNull;
    for s in steps {
        match s {
            Step::Key(k) => {
                send(*k, true, none, None);
                send(*k, false, none, None);
            }
            Step::Text(t) => {
                send(0, true, none, Some(t));
                send(0, false, none, Some(t));
            }
            Step::Original => {
                if let Some(o) = original {
                    let k = o.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16;
                    send(k, true, o.get_flags(), None);
                }
            }
        }
        if delay_us > 0 {
            std::thread::sleep(Duration::from_micros(delay_us.into()));
        }
    }
}

/// A shortcut such as ⌘C (`flags` = Command), at the HID level.
pub fn post_shortcut(keycode: u16, flags: CGEventFlags) {
    let Ok(src) = CGEventSource::new(CGEventSourceStateID::Private) else {
        return;
    };
    for down in [true, false] {
        if let Ok(ev) = CGEvent::new_keyboard_event(src.clone(), keycode, down) {
            ev.set_flags(flags);
            ev.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, TAG);
            ev.post(CGEventTapLocation::HID);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Lang::*;

    fn t(s: &str) -> Step {
        Step::Text(s.encode_utf16().collect())
    }

    fn km() -> KeyMap {
        KeyMap::us_russian()
    }

    #[test]
    fn boundary_switch_reposts_space_as_original() {
        // "ghbdtn " -> "привет ": space (49) is a copy of the original key.
        let p = plan(6, "привет", Some((49, false, false)), Ru, &km());
        let mut want: Vec<Step> = (0..6).map(|_| Step::Key(51)).collect();
        want.extend([t("привет"), Step::Original]);
        assert_eq!(p, want);
        for k in [48, 36, 76] {
            assert_eq!(
                plan(0, "", Some((k, false, false)), Ru, &km()),
                [Step::Original]
            );
        }
    }

    #[test]
    fn letter_trigger_typed_in_new_layout() {
        // Early switch on "ghbd": 3 deleted, "при" typed, then the 'd' key (2) as RU 'в'.
        let p = plan(3, "при", Some((2, false, false)), Ru, &km());
        assert_eq!(p[3..], [t("прив")]);
        // Shift and Caps Lock give capitals; Caps does not shift digits/punctuation.
        assert_eq!(plan(0, "", Some((17, true, false)), Ru, &km()), [t("Е")]);
        assert_eq!(plan(0, "", Some((17, false, true)), Ru, &km()), [t("Е")]);
        assert_eq!(plan(0, "", Some((18, false, true)), Ru, &km()), [t("1")]);
        // Punctuation boundary: ',' key (43) in EN after switching back from RU.
        assert_eq!(
            plan(0, "hello", Some((43, false, false)), En, &km()),
            [t("hello,")]
        );
        // Unmapped key: falls back to the original event.
        assert_eq!(
            plan(0, "x", Some((100, false, false)), En, &km()),
            [t("x"), Step::Original]
        );
    }

    #[test]
    fn no_repost_and_whitespace_in_insert() {
        // on_convert_last: word plus its tail, no repost.
        assert_eq!(
            plan(2, "да \t\n", None, Ru, &km()),
            [
                Step::Key(51),
                Step::Key(51),
                t("да "),
                Step::Key(48),
                Step::Key(36)
            ]
        );
        assert!(plan(0, "", None, En, &km()).is_empty());
    }

    #[test]
    fn chunks_of_20_units_never_split_surrogates() {
        let s = "a".repeat(19) + "😀" + &"b".repeat(25);
        let mut steps = Vec::new();
        text_steps(&mut steps, &s);
        let lens: Vec<usize> = steps
            .iter()
            .map(|s| match s {
                Step::Text(u) => u.len(),
                _ => panic!(),
            })
            .collect();
        assert_eq!(lens, [19, 20, 7]);
        let joined: Vec<u16> = steps
            .iter()
            .flat_map(|s| match s {
                Step::Text(u) => u.clone(),
                _ => vec![],
            })
            .collect();
        assert_eq!(String::from_utf16(&joined).unwrap(), s);
    }
}
