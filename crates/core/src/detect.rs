use crate::layout::Lang;
use fst::{Automaton, IntoStreamer, Streamer};

static EN_DICT: &[u8] = include_bytes!("../../../assets/models/en.dict.fst");
static EN_TRI: &[u8] = include_bytes!("../../../assets/models/en.tri.fst");
static RU_DICT: &[u8] = include_bytes!("../../../assets/models/ru.dict.fst");
static RU_TRI: &[u8] = include_bytes!("../../../assets/models/ru.tri.fst");

/// Dictionary word score: DICT_BASE + DICT_W * log10(count).
const DICT_BASE: f32 = -0.5;
const DICT_W: f32 = 0.25;
/// Penalty per letter one reading loses to outer stripping while the other reading keeps it.
const STRAY: f32 = 1.0;
/// Switch when score(other) - score(typed) exceeds this.
const MARGIN: f32 = 0.8;
/// MARGIN shrinks by APP_BIAS * (P(other | app) - 0.5).
const APP_BIAS: f32 = 0.5;
/// Never switch to a reading scoring below this (URLs, file names: `google.com`).
const MIN_OTHER: f32 = -1.9;
/// Typed with punctuation inside and at most this many letters after stripping (`a.m.`, `Ph.D.`)
/// is replaced only by a dictionary word.
const ABBR_MAX: usize = 4;
/// Length-2 words switch only to one of the top N dictionary words.
const TOP_SHORT: usize = 5_000;
/// A typed dictionary word yields to an other reading at least this many times more frequent
/// (subtitle junk: `dct` 12 vs `все` 722 378). Not lower: `руку` must survive `here` (150x).
pub const FREQ_RATIO: u64 = 1_000;
/// Length 2 only: against one of the top TOP_TINY words this ratio suffices (`lf` vs `да` is 63x).
const TOP_TINY: usize = 100;
const FREQ_RATIO_TINY: u64 = 30;
/// Early switch: minimum prefix length. 4, not 3: a 4-letter acronym (`tldr`) is complete and hits the exception list before it can be switched.
const PREFIX_MIN: usize = 4;
/// Early switch: the other reading must start one of the top N dictionary words.
const TOP_PREFIX: usize = 50_000;
/// Early switch: a typed trigram at least this costly (-log10 P * 1000) marks garbage.
const PREFIX_TRI_COST: u64 = 3_000;

pub struct LangModel {
    dict: fst::Map<&'static [u8]>,
    tri: fst::Map<&'static [u8]>,
    /// Cost of an unseen trigram.
    floor: u64,
    /// Counts at ranks TOP_TINY, TOP_SHORT and TOP_PREFIX.
    top_tiny: u64,
    top_short: u64,
    top_prefix: u64,
}

impl LangModel {
    fn new(dict: &'static [u8], tri: &'static [u8]) -> LangModel {
        let dict = fst::Map::new(dict).expect("embedded dict");
        let tri = fst::Map::new(tri).expect("embedded trigrams");
        let floor = tri.get("\u{1}").expect("trigram floor");
        let mut counts = dict.stream().into_values();
        let mut nth = |n: usize| *counts.select_nth_unstable_by(n - 1, |a, b| b.cmp(a)).1;
        let (top_tiny, top_short, top_prefix) = (nth(TOP_TINY), nth(TOP_SHORT), nth(TOP_PREFIX));
        LangModel {
            dict,
            tri,
            floor,
            top_tiny,
            top_short,
            top_prefix,
        }
    }

    /// Dictionary count, trying `ё` as `е` when the exact form is missing.
    fn count(&self, w: &str) -> Option<u64> {
        self.dict.get(w).or_else(|| {
            w.contains('ё')
                .then(|| self.dict.get(w.replace('ё', "е")))
                .flatten()
        })
    }

    /// (sum, max, n) of trigram costs over `^^w` plus `$` when `end`.
    fn costs(&self, w: &str, end: bool) -> (u64, u64, u64) {
        let (mut a, mut b) = ('^', '^');
        let (mut sum, mut max, mut n) = (0, 0, 0);
        for c in w.chars().chain(end.then_some('$')) {
            let mut buf = [0u8; 12];
            let mut len = 0;
            for ch in [a, b, c] {
                len += ch.encode_utf8(&mut buf[len..]).len();
            }
            let cost = self.tri.get(&buf[..len]).unwrap_or(self.floor);
            (sum, max, n) = (sum + cost, max.max(cost), n + 1);
            (a, b) = (b, c);
        }
        (sum, max, n)
    }

    fn has_prefix(&self, p: &str, min_count: u64) -> bool {
        let mut s = self
            .dict
            .search(fst::automaton::Str::new(p).starts_with())
            .into_stream();
        while let Some((_, c)) = s.next() {
            if c >= min_count {
                return true;
            }
        }
        false
    }
}

pub struct Detector {
    en: LangModel,
    ru: LangModel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Keep,
    Switch,
}

/// User-specific evidence; implemented by learn::UserData in Task 7. Default impl = no evidence.
pub trait Evidence {
    fn is_exception(&self, _word_lower: &str) -> bool {
        false
    }
    fn learned(&self, _word_lower: &str, _lang: Lang) -> u32 {
        0
    }
    fn app_prior(&self, _app: &str, _lang: Lang) -> f32 {
        0.5
    }
    /// True when `prefix_lower` starts an exception word (no early switch toward it).
    fn is_exception_prefix(&self, _prefix_lower: &str) -> bool {
        false
    }
}

pub const LEARNED_K: u32 = 4;

fn margin(ev: &dyn Evidence, app: &str, other_lang: Lang) -> f32 {
    MARGIN - APP_BIAS * (ev.app_prior(app, other_lang) - 0.5)
}

fn is_letter(c: char, lang: Lang) -> bool {
    match lang {
        Lang::En => c.is_ascii_lowercase(),
        Lang::Ru => ('а'..='я').contains(&c) || c == 'ё',
    }
}

/// Lowercase, strip outer non-letters; false when a non-letter other than `-` (and `'` for EN) is left inside.
pub(crate) fn clean(word: &str, lang: Lang) -> (String, bool) {
    let lower = word.to_lowercase();
    let w = lower.trim_matches(|c| !is_letter(c, lang));
    let ok = w
        .chars()
        .all(|c| is_letter(c, lang) || c == '-' || (c == '\'' && lang == Lang::En));
    (w.to_string(), ok)
}

/// Letter patterns that no word outside the dictionary has.
fn impossible(w: &str, lang: Lang) -> bool {
    let mut it = w.chars();
    let (mut a, mut b) = (it.next(), it.next());
    for c in it {
        if a == b && b == Some(c) {
            return true;
        }
        (a, b) = (b, Some(c));
    }
    match lang {
        Lang::Ru => w.starts_with(['ъ', 'ь', 'ы']),
        Lang::En => w.chars().count() >= 5 && !w.contains(['a', 'e', 'i', 'o', 'u', 'y']),
    }
}

impl Detector {
    pub fn embedded() -> Detector {
        Detector {
            en: LangModel::new(EN_DICT, EN_TRI),
            ru: LangModel::new(RU_DICT, RU_TRI),
        }
    }

    fn model(&self, lang: Lang) -> &LangModel {
        match lang {
            Lang::En => &self.en,
            Lang::Ru => &self.ru,
        }
    }

    /// Exact dictionary lookup (with the `ё` -> `е` fallback `decide` uses).
    pub fn is_dict_word(&self, word_lower: &str, lang: Lang) -> bool {
        self.model(lang).count(word_lower).is_some()
    }

    pub fn score(&self, word: &str, lang: Lang) -> f32 {
        let (w, ok) = clean(word, lang);
        self.score_clean(&w, ok, lang)
    }

    fn score_clean(&self, w: &str, ok: bool, lang: Lang) -> f32 {
        if !ok || w.is_empty() {
            return f32::NEG_INFINITY;
        }
        let m = self.model(lang);
        if let Some(c) = m.count(w) {
            return DICT_BASE + DICT_W * (c as f32).log10();
        }
        if impossible(w, lang) {
            return f32::NEG_INFINITY;
        }
        let (sum, _, n) = m.costs(w, true);
        -(sum as f32) / (n as f32) / 1000.0
    }

    pub fn decide(
        &self,
        typed: &str,
        typed_lang: Lang,
        other: &str,
        ev: &dyn Evidence,
        app: &str,
    ) -> Decision {
        use Decision::*;
        if typed.chars().any(char::is_numeric) {
            return Keep;
        }
        let other_lang = typed_lang.other();
        let ((t, t_ok), (o, o_ok)) = (clean(typed, typed_lang), clean(other, other_lang));
        let (tn, on) = (t.chars().count(), o.chars().count());
        // Typed needs a letter of its own; the length rule uses the longer reading because outer
        // typed punctuation can be letters of the other layout (`'nj` -> `это`).
        if tn == 0 || tn.max(on) <= 1 {
            return Keep;
        }
        if ev.is_exception(&t) || ev.learned(&t, typed_lang) >= LEARNED_K {
            return Keep;
        }
        if ev.learned(&o, other_lang) >= LEARNED_K {
            return Switch;
        }
        let (tm, om) = (self.model(typed_lang), self.model(other_lang));
        let t_count = if t_ok { tm.count(&t) } else { None };
        let o_count = if o_ok { om.count(&o) } else { None };
        let rarer = |r: u64| {
            t_count
                .zip(o_count)
                .is_some_and(|(t, o)| o >= t.saturating_mul(r))
        };
        if tn.max(on) == 2 {
            let o_top = |n| o_count.is_some_and(|c| c >= n);
            let switch = o_top(om.top_short)
                && (t_count.is_none()
                    || rarer(FREQ_RATIO)
                    || (o_top(om.top_tiny) && rarer(FREQ_RATIO_TINY)));
            return if switch { Switch } else { Keep };
        }
        // A dictionary word that explains every typed letter is kept unless the other is far more frequent.
        if t_count.is_some() && tn >= on {
            return if rarer(FREQ_RATIO) { Switch } else { Keep };
        }
        if !t_ok && tn <= ABBR_MAX && o_count.is_none() {
            return Keep;
        }
        let st = self.score_clean(&t, t_ok, typed_lang) - STRAY * on.saturating_sub(tn) as f32;
        let so = self.score_clean(&o, o_ok, other_lang) - STRAY * tn.saturating_sub(on) as f32;
        if so >= MIN_OTHER && so - st > margin(ev, app, other_lang) {
            Switch
        } else {
            Keep
        }
    }

    /// Mid-word early switch: true only with very high confidence (see rules).
    pub fn decide_prefix(
        &self,
        typed: &str,
        typed_lang: Lang,
        other: &str,
        ev: &dyn Evidence,
    ) -> bool {
        let n = typed.chars().count();
        if n < PREFIX_MIN || typed.chars().any(char::is_numeric) {
            return false;
        }
        let other_lang = typed_lang.other();
        let ((t, t_ok), (o, o_ok)) = (clean(typed, typed_lang), clean(other, other_lang));
        // Both readings must be pure letters: no stripping, nothing implausible (so typed has >= PREFIX_MIN letters).
        if !(t_ok && o_ok && t.chars().count() == n && o.chars().count() == n) {
            return false;
        }
        if ev.is_exception(&t)
            || ev.is_exception_prefix(&t)
            || ev.learned(&t, typed_lang) >= LEARNED_K
        {
            return false;
        }
        let (tm, om) = (self.model(typed_lang), self.model(other_lang));
        (impossible(&t, typed_lang) || tm.costs(&t, false).1 >= PREFIX_TRI_COST)
            && !tm.has_prefix(&t, 0)
            && om.has_prefix(&o, om.top_prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Decision::*;
    use Lang::*;
    use std::sync::LazyLock;

    static D: LazyLock<Detector> = LazyLock::new(Detector::embedded);

    struct NoEv;
    impl Evidence for NoEv {}

    /// Exception set, learned words (count LEARNED_K) and P(lang | app) for the other layout.
    #[derive(Default)]
    struct Ev {
        exc: Vec<&'static str>,
        learned: Vec<(&'static str, Lang)>,
        prior: Option<(Lang, f32)>,
    }
    impl Evidence for Ev {
        fn is_exception(&self, w: &str) -> bool {
            self.exc.contains(&w)
        }
        fn learned(&self, w: &str, l: Lang) -> u32 {
            if self.learned.contains(&(w, l)) {
                LEARNED_K
            } else {
                0
            }
        }
        fn app_prior(&self, _app: &str, l: Lang) -> f32 {
            match self.prior {
                Some((pl, p)) if pl == l => p,
                Some((_, p)) => 1.0 - p,
                None => 0.5,
            }
        }
    }

    fn d(typed: &str, lang: Lang, other: &str) -> Decision {
        D.decide(typed, lang, other, &NoEv, "")
    }

    #[test]
    fn wrong_layout_switches_right_layout_keeps() {
        assert_eq!(d("ghbdtn", En, "привет"), Switch);
        assert_eq!(d("Ghbdtn", En, "Привет"), Switch);
        assert_eq!(d("руддщ", Ru, "hello"), Switch);
        assert_eq!(d("hello", En, "руддщ"), Keep);
        assert_eq!(d("привет", Ru, "ghbdtn"), Keep);
    }

    #[test]
    fn digit_keeps() {
        assert_eq!(d("ntcn1", En, "тест1"), Keep);
    }

    #[test]
    fn single_letter_keeps() {
        assert_eq!(d("f", En, "а"), Keep);
        assert_eq!(d(";", En, "ж"), Keep);
    }

    #[test]
    fn punctuation_only_keeps() {
        for (typed, other) in [
            ("''", "ээ"),
            ("\"\"", "ЭЭ"),
            ("'''", "эээ"),
            ("\"\"\"", "ЭЭЭ"),
            ("\"'", "Ээ"),
            ("\"{", "ЭХ"),
        ] {
            assert_eq!(d(typed, En, other), Keep, "{typed}");
        }
        assert!(!D.decide_prefix("''''", En, "ээээ", &NoEv));
    }

    #[test]
    fn one_typed_letter_follows_the_longer_reading() {
        // `[f`: one EN letter, but both keys are Russian letters; "ха" is not a top-100 word.
        assert_eq!(d("[f", En, "ха"), Keep);
        assert_eq!(d("'nj", En, "это"), Switch);
    }

    #[test]
    fn exception_and_learned_typed_keep() {
        let ev = Ev {
            exc: vec!["ghbdtn"],
            ..Ev::default()
        };
        assert_eq!(D.decide("Ghbdtn", En, "Привет", &ev, ""), Keep);
        let ev = Ev {
            learned: vec![("ghbdtn", En)],
            ..Ev::default()
        };
        assert_eq!(D.decide("ghbdtn", En, "привет", &ev, ""), Keep);
    }

    #[test]
    fn learned_other_switches() {
        let ev = Ev {
            learned: vec![("руддщ", Ru)],
            ..Ev::default()
        };
        assert_eq!(D.decide("hello", En, "руддщ", &ev, ""), Switch);
    }

    #[test]
    fn dict_lookup_falls_back_to_yo_as_ye() {
        // Only "привет" is in the dictionary, "привёт" is not.
        assert_eq!(D.score("привёт", Ru), D.score("привет", Ru));
        assert!(D.score("привет", Ru) > D.score("пркшщв", Ru));
    }

    #[test]
    fn frequent_words_score_higher() {
        assert!(D.score("привет", Ru) > D.score("прив", Ru));
        assert!(D.score("hello", En) > D.score("herb", En));
    }

    #[test]
    fn strips_outer_non_letters() {
        assert_eq!(D.score(";tyf", En), D.score("tyf", En));
        assert_eq!(D.score("«привет»", Ru), D.score("привет", Ru));
        assert_eq!(D.score("'.,", En), f32::NEG_INFINITY);
    }

    #[test]
    fn inner_non_letters_are_implausible() {
        assert_eq!(D.score("j,sxyj", En), f32::NEG_INFINITY);
        assert_eq!(D.score("ghb[jlb", En), f32::NEG_INFINITY);
        assert!(D.score("don't", En) > f32::NEG_INFINITY);
        assert!(D.score("кто-то", Ru) > f32::NEG_INFINITY);
    }

    #[test]
    fn impossible_patterns() {
        assert_eq!(D.score("ьпрк", Ru), f32::NEG_INFINITY);
        assert_eq!(D.score("ыва", Ru), f32::NEG_INFINITY);
        assert_eq!(D.score("ооокс", Ru), f32::NEG_INFINITY);
        assert_eq!(D.score("bcdfgh", En), f32::NEG_INFINITY);
        // Dictionary words are never impossible.
        assert!(D.score("ммм", Ru) > f32::NEG_INFINITY);
        assert!(D.score("rhythm", En) > f32::NEG_INFINITY);
    }

    #[test]
    fn length_two_needs_top_word() {
        assert_eq!(d("ok", En, "щл"), Keep);
        assert_eq!(d("щл", Ru, "ok"), Switch);
        // "ns" (292) and "lf" (18 264) are English dictionary words, but far rarer than "ты", "да".
        assert_eq!(d("ns", En, "ты"), Switch);
        assert_eq!(d("lf", En, "да"), Switch);
        assert_eq!(d("ye", En, "ну"), Switch);
        // "вк" is 800 times rarer than "dr", but "dr" is not among the very top words.
        assert_eq!(d("вк", Ru, "dr"), Keep);
        assert_eq!(d("no", En, "тщ"), Keep);
    }

    #[test]
    fn keeps_dictionary_word_unless_other_is_far_more_frequent() {
        // "руки" is ten times more frequent, but "herb" is a word.
        assert_eq!(d("herb", En, "руки"), Keep);
        assert_eq!(d("here", En, "руку"), Keep);
        // "here" is 150 times more frequent than "руку": still not enough.
        assert_eq!(d("руку", Ru, "here"), Keep);
        assert_eq!(d("рук", Ru, "her"), Keep);
        assert_eq!(d("лун", Ru, "key"), Keep);
        // Subtitle junk entries lose to a word FREQ_RATIO times more frequent.
        for (typed, other) in [
            ("dct", "все"),
            ("ult", "где"),
            ("dfc", "вас"),
            ("ktn", "лет"),
            ("ldf", "два"),
        ] {
            assert_eq!(d(typed, En, other), Switch, "{typed}");
        }
        assert_eq!(d("рун", Ru, "hey"), Switch);
        assert_eq!(d("ину", Ru, "bye"), Switch);
    }

    #[test]
    fn exceptions_beat_frequency() {
        let ev = Ev {
            exc: vec!["dct", "lf"],
            ..Ev::default()
        };
        assert_eq!(D.decide("dct", En, "все", &ev, ""), Keep);
        assert_eq!(D.decide("lf", En, "да", &ev, ""), Keep);
    }

    #[test]
    fn stray_punctuation_counts_against_its_reading() {
        // "'nj" strips to the dictionary word "nj", but "это" explains every key.
        assert_eq!(d("'nj", En, "это"), Switch);
        assert_eq!(d("dct[", En, "всех"), Switch);
        assert_eq!(d(";tyf", En, "жена"), Switch);
        assert_eq!(d("hello,", En, "руддщб"), Keep);
        assert_eq!(d("ok.", En, "щлю"), Keep);
    }

    #[test]
    fn short_dotted_abbreviations_need_dictionary_word() {
        assert_eq!(d("a.m.", En, "фюью"), Keep);
        assert_eq!(d("e.g.", En, "уюпю"), Keep);
        // Longer words with punctuation inside still switch to a plausible non-dictionary word.
        assert_eq!(d("cf,kt", En, "сабле"), Switch);
    }

    #[test]
    fn implausible_other_never_wins() {
        assert_eq!(d("google.com", En, "пщщпдуюсщь"), Keep);
        assert_eq!(d("next.js", En, "тучеюоы"), Keep);
    }

    #[test]
    fn app_prior_shifts_margin() {
        let to_ru = |p| Ev {
            prior: Some((Ru, p)),
            ..Ev::default()
        };
        assert!(margin(&to_ru(0.9), "", Ru) < margin(&NoEv, "", Ru));
        assert!(margin(&to_ru(0.1), "", Ru) > margin(&NoEv, "", Ru));
        // Prior never overrides a clear case.
        assert_eq!(D.decide("hello", En, "руддщ", &to_ru(1.0), ""), Keep);
        assert_eq!(D.decide("ghbdtn", En, "привет", &to_ru(0.0), ""), Switch);
    }

    #[test]
    fn prefix_switches_only_on_garbage() {
        let p = |t, l, o| D.decide_prefix(t, l, o, &NoEv);
        assert!(p("ghbd", En, "прив"));
        assert!(p("Ghbdt", En, "Приве"));
        assert!(p("руддщ", Ru, "hello"));
        assert!(!p("ghb", En, "при")); // "ghb" is an English word
        assert!(!p("hel", En, "рук"));
        assert!(!p("gh", En, "пр"));
        assert!(!p("tld", En, "едв")); // shorter than PREFIX_MIN
        assert!(!p("ghbd1", En, "прив1"));
        let ev = Ev {
            exc: vec!["ghbd"],
            ..Ev::default()
        };
        assert!(!D.decide_prefix("ghbd", En, "прив", &ev));
    }
}
