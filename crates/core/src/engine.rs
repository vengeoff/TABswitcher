use crate::detect::{Decision, Detector, Evidence, clean};
use crate::layout::{KeyMap, Lang};
use crate::settings::Settings;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyInput {
    pub keycode: u16,
    pub shift: bool,
    pub caps: bool,
    pub cmd: bool,
    pub ctrl: bool,
    pub opt: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    /// Delete `delete` chars before the caret, type `insert`, switch layout if `switch_to`,
    /// then (if `repost`) re-post the triggering key event so it is produced in the new layout.
    Replace {
        delete: usize,
        insert: String,
        switch_to: Option<Lang>,
        repost: bool,
        caps_off: bool,
    },
}

/// Learning hooks; implemented by learn::UserData in Task 7.
pub trait LearnSink {
    fn undo(&mut self, typed_lower: &str, lang: Lang);
    fn manual(&mut self, word_lower: &str, lang: Lang);
    fn accepted(&mut self, word_lower: &str, lang: Lang, app: &str);
    fn autoreplace(&self, word: &str) -> Option<String>;
}

pub trait UserState: Evidence + LearnSink {}
impl<T: Evidence + LearnSink> UserState for T {}

const BACKSPACE: u16 = 51;
/// Escape, arrows, Home, End, PageUp, PageDown, ForwardDelete.
const RESET_KEYS: [u16; 10] = [53, 123, 124, 125, 126, 115, 119, 116, 121, 117];

/// Boundary keys missing from the key map: Space, Tab, Return, keypad Enter.
fn whitespace(keycode: u16) -> Option<char> {
    match keycode {
        49 => Some(' '),
        48 => Some('\t'),
        36 | 76 => Some('\n'),
        _ => None,
    }
}

/// A word on screen: `typed` in layout `lang`; `other` is the same keys in the other layout.
struct Word {
    typed: String,
    other: String,
    lang: Lang,
    /// Already switched (auto or by hand): no further auto switch for this word.
    switched: bool,
}

impl Word {
    fn new(lang: Lang) -> Word {
        Word {
            typed: String::new(),
            other: String::new(),
            lang,
            switched: false,
        }
    }

    fn len(&self) -> usize {
        self.typed.chars().count()
    }

    /// The word is now shown in the other layout.
    fn flip(&mut self) {
        std::mem::swap(&mut self.typed, &mut self.other);
        self.lang = self.lang.other();
    }
}

/// Lowercase letters-only form the detector and learning use.
fn lower(w: &str, lang: Lang) -> String {
    clean(w, lang).0
}

/// `ПРивет` -> `Привет`.
fn two_capitals(w: &str) -> Option<String> {
    let mut it = w.chars();
    let (a, b) = (it.next()?, it.next()?);
    let rest = it.as_str();
    (a.is_uppercase()
        && b.is_uppercase()
        && rest.chars().any(char::is_lowercase)
        && !rest.chars().any(char::is_uppercase))
    .then(|| format!("{a}{}{rest}", b.to_lowercase()))
}

/// `пРИВЕТ` (Caps Lock on, Shift on the first letter) -> `Привет`.
fn caps_inverted(w: &str) -> Option<String> {
    let mut it = w.chars();
    let a = it.next()?;
    let rest = it.as_str();
    (a.is_lowercase()
        && rest.chars().filter(|c| c.is_uppercase()).count() >= 2
        && !rest.chars().any(char::is_lowercase))
    .then(|| {
        a.to_uppercase()
            .chain(rest.to_lowercase().chars())
            .collect()
    })
}

pub struct Engine {
    keymap: KeyMap,
    detector: Detector,
    settings: Settings,
    user: Box<dyn UserState>,
    /// Word being typed; empty between words.
    cur: Word,
    /// Last completed word and the boundary chars typed after it (for on_convert_last).
    prev: Option<(Word, String)>,
    /// Right after an auto switch, until the next key: the layout the word was typed in and,
    /// for a boundary switch, the boundary char in that layout.
    undo: Option<(Lang, Option<char>)>,
    /// Last completed word (lower, lang, app); accepted at the next word boundary or reset.
    pending: Option<(String, Lang, String)>,
}

impl Engine {
    pub fn new(
        keymap: KeyMap,
        detector: Detector,
        settings: Settings,
        user: Box<dyn UserState>,
    ) -> Engine {
        Engine {
            keymap,
            detector,
            settings,
            user,
            cur: Word::new(Lang::En),
            prev: None,
            undo: None,
            pending: None,
        }
    }

    pub fn set_settings(&mut self, s: Settings) {
        self.settings = s;
    }

    pub fn on_key(&mut self, k: KeyInput, layout: Lang, app: &str) -> Action {
        if !self.settings.enabled {
            return Action::None;
        }
        self.undo = None;
        if k.cmd || k.ctrl || k.opt || RESET_KEYS.contains(&k.keycode) {
            self.on_reset();
            return Action::None;
        }
        if k.keycode == BACKSPACE {
            if self.cur.typed.pop().is_some() {
                self.cur.other.pop();
            } else {
                self.prev = None;
            }
            return Action::None;
        }
        // Layout switched by hand mid-word: the word on screen is mixed.
        if !self.cur.typed.is_empty() && layout != self.cur.lang {
            self.on_reset();
        }
        let (here, there) = match whitespace(k.keycode) {
            Some(c) => (c, c),
            None => match self.key_char(layout, k) {
                Some(c) => (c, self.key_char(layout.other(), k).unwrap_or(c)),
                None => {
                    self.on_reset();
                    return Action::None;
                }
            },
        };
        if here.is_alphabetic()
            || there.is_alphabetic()
            || here.is_numeric()
            || (!self.cur.typed.is_empty() && matches!(here, '\'' | '-'))
        {
            self.push(here, there, layout, app)
        } else {
            self.boundary(k, here, there, app)
        }
    }

    pub fn on_reset(&mut self) {
        self.flush_pending();
        self.cur = Word::new(Lang::En);
        self.prev = None;
        self.undo = None;
    }

    pub fn on_convert_last(&mut self, layout: Lang) -> Action {
        if !self.settings.enabled {
            return Action::None;
        }
        // An auto switch the user already reverted by hand is not undone again.
        let undo = self.undo.take().filter(|&(lang, _)| layout != lang);
        // Undo targets the same word: cur after an early switch, prev after a boundary switch.
        let (w, mut tail) = if !self.cur.typed.is_empty() {
            (&mut self.cur, None)
        } else if let Some((w, t)) = &mut self.prev {
            (w, Some(t))
        } else {
            return Action::None;
        };
        let delete = w.len() + tail.as_ref().map_or(0, |t| t.chars().count());
        w.flip();
        w.switched = true;
        let typed = lower(&w.typed, w.lang);
        if let Some((_, b)) = undo {
            self.user.undo(&typed, w.lang);
            if let (Some(t), Some(b)) = (tail.as_mut(), b) {
                t.clear();
                t.push(b);
            }
        } else {
            self.user.manual(&typed, w.lang);
        }
        let mut insert = w.typed.clone();
        if let Some(t) = tail {
            insert.push_str(t);
            self.pending = None;
        }
        Action::Replace {
            delete,
            insert,
            switch_to: Some(w.lang),
            repost: false,
            caps_off: false,
        }
    }

    /// Char a key types in `lang`; letters follow Shift xor Caps Lock.
    fn key_char(&self, lang: Lang, k: KeyInput) -> Option<char> {
        let c = self.keymap.char_for(lang, k.keycode, k.shift)?;
        if c.is_alphabetic() {
            self.keymap.char_for(lang, k.keycode, k.shift != k.caps)
        } else {
            Some(c)
        }
    }

    fn excluded(&self, app: &str) -> bool {
        self.settings.excluded_apps.iter().any(|a| a == app)
    }

    fn flush_pending(&mut self) {
        if let Some((w, lang, app)) = self.pending.take() {
            self.user.accepted(&w, lang, &app);
        }
    }

    fn push(&mut self, here: char, there: char, layout: Lang, app: &str) -> Action {
        if self.cur.typed.is_empty() {
            self.cur = Word::new(layout);
        }
        self.cur.typed.push(here);
        self.cur.other.push(there);
        let s = &self.settings;
        let early = s.auto_switch
            && s.early_switch
            && !self.cur.switched
            && self.cur.len() > 3
            && !self.excluded(app)
            && self.detector.decide_prefix(
                &self.cur.typed,
                self.cur.lang,
                &self.cur.other,
                &*self.user,
            );
        if !early {
            return Action::None;
        }
        self.undo = Some((self.cur.lang, None));
        self.cur.flip();
        self.cur.switched = true;
        // The triggering key is re-posted, so it is not part of the insert.
        let mut insert = self.cur.typed.clone();
        insert.pop();
        Action::Replace {
            delete: self.cur.len() - 1,
            insert,
            switch_to: Some(self.cur.lang),
            repost: true,
            caps_off: false,
        }
    }

    fn boundary(&mut self, k: KeyInput, here: char, there: char, app: &str) -> Action {
        if self.cur.typed.is_empty() {
            if let Some((_, tail)) = &mut self.prev {
                tail.push(here);
            }
            return Action::None;
        }
        self.flush_pending();
        let mut w = std::mem::replace(&mut self.cur, Word::new(Lang::En));
        let delete = w.len();
        let replace = |insert, switch_to, caps_off| Action::Replace {
            delete,
            insert,
            switch_to,
            repost: true,
            caps_off,
        };
        let ar = self.user.autoreplace(&w.typed);
        if let Some(r) = ar.or_else(|| self.user.autoreplace(&w.other)) {
            self.prev = None;
            return replace(r, None, false);
        }
        if self.settings.auto_switch
            && !w.switched
            && !self.excluded(app)
            && self
                .detector
                .decide(&w.typed, w.lang, &w.other, &*self.user, app)
                == Decision::Switch
        {
            self.undo = Some((w.lang, Some(here)));
            w.flip();
            let (insert, lang) = (w.typed.clone(), w.lang);
            self.finish(w, there, app);
            return replace(insert, Some(lang), false);
        }
        let s = &self.settings;
        let fix = if let Some(f) = two_capitals(&w.typed).filter(|_| s.fix_two_capitals) {
            Some((f, false))
        } else {
            caps_inverted(&w.typed)
                .filter(|_| s.fix_caps_lock && k.caps)
                .map(|f| (f, true))
        };
        let action = match fix {
            Some((f, caps_off)) => {
                w.other = self.keymap.convert(&f, w.lang, w.lang.other());
                w.typed.clone_from(&f);
                replace(f, None, caps_off)
            }
            None => Action::None,
        };
        self.finish(w, here, app);
        action
    }

    fn finish(&mut self, w: Word, tail: char, app: &str) {
        self.pending = Some((lower(&w.typed, w.lang), w.lang, app.to_string()));
        self.prev = Some((w, tail.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::LEARNED_K;
    use Lang::*;
    use std::sync::{Arc, Mutex};

    const APP: &str = "com.test";

    #[derive(Default)]
    struct Stub {
        exc: Vec<&'static str>,
        learned: Vec<(&'static str, Lang)>,
        ar: Vec<(&'static str, &'static str)>,
        log: Arc<Mutex<Vec<String>>>,
    }

    impl Evidence for Stub {
        fn is_exception(&self, w: &str) -> bool {
            self.exc.contains(&w)
        }
        fn is_exception_prefix(&self, p: &str) -> bool {
            self.exc.iter().any(|e| e.starts_with(p))
        }
        fn learned(&self, w: &str, l: Lang) -> u32 {
            if self.learned.contains(&(w, l)) {
                LEARNED_K
            } else {
                0
            }
        }
    }

    impl LearnSink for Stub {
        fn undo(&mut self, w: &str, l: Lang) {
            self.log.lock().unwrap().push(format!("undo:{w}:{l:?}"));
        }
        fn manual(&mut self, w: &str, l: Lang) {
            self.log.lock().unwrap().push(format!("manual:{w}:{l:?}"));
        }
        fn accepted(&mut self, w: &str, l: Lang, app: &str) {
            self.log
                .lock()
                .unwrap()
                .push(format!("accepted:{w}:{l:?}:{app}"));
        }
        fn autoreplace(&self, w: &str) -> Option<String> {
            self.ar
                .iter()
                .find(|(f, _)| *f == w)
                .map(|(_, t)| t.to_string())
        }
    }

    /// Engine plus a fake mac layer: tracks the layout across switches.
    struct Sim {
        e: Engine,
        km: KeyMap,
        layout: Lang,
        log: Arc<Mutex<Vec<String>>>,
    }

    impl Sim {
        fn new(f: impl FnOnce(&mut Settings), stub: Stub) -> Sim {
            let mut s = Settings::default();
            f(&mut s);
            let log = stub.log.clone();
            let e = Engine::new(
                KeyMap::us_russian(),
                Detector::embedded(),
                s,
                Box::new(stub),
            );
            Sim {
                e,
                km: KeyMap::us_russian(),
                layout: En,
                log,
            }
        }

        fn plain() -> Sim {
            Sim::new(|s| s.early_switch = false, Stub::default())
        }

        fn key(&self, c: char, from: Lang) -> KeyInput {
            let (keycode, shift) = match c {
                ' ' => (49, false),
                _ => self.km.key_for(from, c).unwrap(),
            };
            KeyInput {
                keycode,
                shift,
                ..KeyInput::default()
            }
        }

        fn press(&mut self, k: KeyInput) -> Action {
            let a = self.e.on_key(k, self.layout, APP);
            self.follow(&a);
            a
        }

        /// Presses the keys that type `s` in layout `from` (the current layout may differ).
        fn typ(&mut self, s: &str, from: Lang) -> Vec<Action> {
            s.chars().map(|c| self.press(self.key(c, from))).collect()
        }

        fn convert(&mut self) -> Action {
            let a = self.e.on_convert_last(self.layout);
            self.follow(&a);
            a
        }

        fn follow(&mut self, a: &Action) {
            if let Action::Replace {
                switch_to: Some(l), ..
            } = a
            {
                self.layout = *l;
            }
        }

        fn calls(&self) -> Vec<String> {
            self.log.lock().unwrap().clone()
        }
    }

    fn rep(delete: usize, insert: &str, switch_to: Option<Lang>, repost: bool) -> Action {
        Action::Replace {
            delete,
            insert: insert.into(),
            switch_to,
            repost,
            caps_off: false,
        }
    }

    fn none(n: usize) -> Vec<Action> {
        vec![Action::None; n]
    }

    fn with_last(mut v: Vec<Action>, a: Action) -> Vec<Action> {
        *v.last_mut().unwrap() = a;
        v
    }

    #[test]
    fn wrong_layout_word_switches_on_space() {
        let mut s = Sim::plain();
        assert_eq!(
            s.typ("ghbdtn ", En),
            with_last(none(7), rep(6, "привет", Some(Ru), true))
        );
        assert_eq!(s.layout, Ru);
    }

    #[test]
    fn right_layout_word_keeps() {
        let mut s = Sim::plain();
        assert_eq!(s.typ("hello ", En), none(6));
        s.layout = Ru;
        assert_eq!(s.typ("привет ", Ru), none(7));
    }

    #[test]
    fn punctuation_key_is_a_boundary_and_reposted() {
        let mut s = Sim::plain();
        // `!` is shift+1 in both layouts.
        assert_eq!(
            s.typ("ghbdtn!", En),
            with_last(none(7), rep(6, "привет", Some(Ru), true))
        );
    }

    #[test]
    fn digits_stay_in_the_word() {
        let mut s = Sim::plain();
        assert_eq!(s.typ("ntcn1 ", En), none(6));
    }

    #[test]
    fn backspace_pops_one_key() {
        let mut s = Sim::plain();
        s.typ("ghbdtx", En);
        assert_eq!(
            s.press(KeyInput {
                keycode: 51,
                ..KeyInput::default()
            }),
            Action::None
        );
        assert_eq!(
            s.typ("n ", En),
            vec![Action::None, rep(6, "привет", Some(Ru), true)]
        );
    }

    #[test]
    fn reset_drops_the_word() {
        let mut s = Sim::plain();
        s.typ("ghbdtn", En);
        s.e.on_reset();
        assert_eq!(s.typ(" ", En), none(1));
        assert_eq!(s.convert(), Action::None);
        // A cmd shortcut resets too.
        s.typ("ghbdtn", En);
        let cmd_a = KeyInput {
            keycode: 0,
            cmd: true,
            ..KeyInput::default()
        };
        assert_eq!(s.press(cmd_a), Action::None);
        assert_eq!(s.typ(" ", En), none(1));
    }

    #[test]
    fn undo_restores_original_and_switches_back() {
        let mut s = Sim::plain();
        s.typ("ghbdtn ", En);
        assert_eq!(s.convert(), rep(7, "ghbdtn ", Some(En), false));
        assert_eq!(s.calls(), ["undo:ghbdtn:En"]);
        // Hotkey again: manual convert of the same word.
        assert_eq!(s.convert(), rep(7, "привет ", Some(Ru), false));
        assert_eq!(s.calls(), ["undo:ghbdtn:En", "manual:привет:Ru"]);
    }

    #[test]
    fn no_undo_after_another_key() {
        let mut s = Sim::plain();
        s.typ("ghbdtn ", En);
        s.typ(" ", En);
        // Second space: the switch is no longer undoable; the previous word is converted with its tail.
        assert_eq!(s.convert(), rep(8, "ghbdtn  ", Some(En), false));
        assert_eq!(s.calls(), ["manual:ghbdtn:En"]);
    }

    #[test]
    fn manual_convert_of_current_and_previous_word() {
        let mut s = Sim::plain();
        s.typ("hello", En);
        assert_eq!(s.convert(), rep(5, "руддщ", Some(Ru), false));
        assert_eq!(s.calls(), ["manual:руддщ:Ru"]);
        // Already converted by hand: no auto switch back at the boundary.
        assert_eq!(s.typ(" ", En), none(1));
        assert_eq!(s.convert(), rep(6, "hello ", Some(En), false));
        assert_eq!(s.calls(), ["manual:руддщ:Ru", "manual:hello:En"]);
    }

    #[test]
    fn accepted_reported_at_next_word_boundary() {
        let mut s = Sim::plain();
        s.typ("hello ", En);
        assert!(s.calls().is_empty());
        s.typ("world ", En);
        assert_eq!(s.calls(), [format!("accepted:hello:En:{APP}")]);
        // A word converted back is not accepted.
        s.convert();
        s.typ("ok ", En);
        assert_eq!(
            s.calls(),
            [format!("accepted:hello:En:{APP}"), "manual:цщкдв:Ru".into()]
        );
    }

    #[test]
    fn autoreplace_typed_then_converted() {
        let stub = Stub {
            ar: vec![("mfg", "manufacturing"), ("спс", "спасибо")],
            ..Stub::default()
        };
        let mut s = Sim::new(|_| {}, stub);
        assert_eq!(
            s.typ("mfg ", En),
            with_last(none(4), rep(3, "manufacturing", None, true))
        );
        assert_eq!(
            s.typ("cgc ", En),
            with_last(none(4), rep(3, "спасибо", None, true))
        );
    }

    #[test]
    fn two_capitals_fixed() {
        let mut s = Sim::plain();
        assert_eq!(
            s.typ("HEllo ", En),
            with_last(none(6), rep(5, "Hello", None, true))
        );
        s.layout = Ru;
        assert_eq!(
            s.typ("ПРивет ", Ru),
            with_last(none(7), rep(6, "Привет", None, true))
        );
        let mut s = Sim::new(|s| s.fix_two_capitals = false, Stub::default());
        assert_eq!(s.typ("HEllo ", En), none(6));
    }

    #[test]
    fn caps_lock_inversion_fixed_and_caps_turned_off() {
        let mut s = Sim::plain();
        s.layout = Ru;
        // Caps Lock on, Shift held for the first letter: `пРИВЕТ`.
        let mut keys: Vec<KeyInput> = "ghbdtn "
            .chars()
            .map(|c| KeyInput {
                caps: true,
                ..s.key(c, En)
            })
            .collect();
        keys[0].shift = true;
        let acts: Vec<Action> = keys.into_iter().map(|k| s.press(k)).collect();
        assert_eq!(
            acts,
            with_last(
                none(7),
                Action::Replace {
                    delete: 6,
                    insert: "Привет".into(),
                    switch_to: None,
                    repost: true,
                    caps_off: true
                }
            )
        );
    }

    #[test]
    fn early_switch_mid_word() {
        let mut s = Sim::new(|_| {}, Stub::default());
        assert_eq!(
            s.typ("ghbd", En),
            with_last(none(4), rep(3, "при", Some(Ru), true))
        );
        assert_eq!(s.layout, Ru);
        // The word goes on in Russian; at the boundary it is a good Russian word.
        assert_eq!(s.typ("tn ", En), none(3));
        assert_eq!(s.convert(), rep(7, "ghbdtn ", Some(En), false));
    }

    #[test]
    fn early_switch_undo_continues_in_original_layout() {
        let mut s = Sim::new(|_| {}, Stub::default());
        s.typ("ghbd", En);
        assert_eq!(s.convert(), rep(4, "ghbd", Some(En), false));
        assert_eq!(s.calls(), ["undo:ghbd:En"]);
        // The rest of the word is not switched again.
        assert_eq!(s.typ("tn ", En), none(3));
    }

    #[test]
    fn no_early_switch_toward_an_exception() {
        let stub = Stub {
            exc: vec!["ghbdtn"],
            ..Stub::default()
        };
        let mut s = Sim::new(|_| {}, stub);
        assert_eq!(s.typ("ghbdtn ", En), none(7));
    }

    #[test]
    fn at_most_one_auto_switch_per_word() {
        // The English reading is learned, so the boundary alone would switch `привет` back.
        let stub = Stub {
            learned: vec![("ghbdtn", En)],
            ..Stub::default()
        };
        let mut s = Sim::new(|_| {}, stub);
        let mut want = none(7);
        want[3] = rep(3, "при", Some(Ru), true);
        assert_eq!(s.typ("ghbdtn ", En), want);
    }

    #[test]
    fn excluded_app_never_switches() {
        let mut s = Sim::new(|s| s.excluded_apps = vec![APP.into()], Stub::default());
        assert_eq!(s.typ("ghbdtn ", En), none(7));
    }

    #[test]
    fn disabled_does_nothing_and_keeps_the_buffer() {
        let mut s = Sim::plain();
        s.typ("ghb", En);
        s.e.set_settings(Settings {
            enabled: false,
            ..Settings::default()
        });
        assert_eq!(s.typ("x ", En), none(2));
        assert_eq!(s.convert(), Action::None);
        s.e.set_settings(Settings {
            early_switch: false,
            ..Settings::default()
        });
        assert_eq!(
            s.typ("dtn ", En),
            with_last(none(4), rep(6, "привет", Some(Ru), true))
        );
    }
}
