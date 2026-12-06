//! `gen-eval`: deterministic eval corpus for `crates/core/tests/eval.rs`.
//!
//! Row: `typed_lang<TAB>typed<TAB>keep|switch<TAB>source`. Every source word gives two rows:
//! typed in its own layout (keep) and typed in the wrong layout via `KeyMap::us_russian()`.
//!
//! Filter rules (none of them looks at the detector):
//! - `dict`: uniform sample of ranks 1..=100k of the model word list (all are dictionary words). No filter.
//! - `held`: uniform sample of ranks 200k..300k of the full alphabet-filtered list, i.e. words the
//!   dictionary does not contain. Dropped when the word is a dictionary word anyway, or when its
//!   wrong-layout reading is a dictionary word of the other language (both readings valid: ambiguous).
//! - Wrong-layout row label: `keep` when the converted text is itself a dictionary word of the
//!   layout it was typed in (we never switch away from a valid word), else `switch`.
//! - `default`: every word of `assets/defaults/exceptions-{en,ru}.txt` in its own layout, `keep`.
//! - `hand`: the `HAND` rows below, labelled by intent; `switch` rows must not be dictionary words.
use crate::{LANGS, ranked};
use std::{fmt::Write, fs, path::Path};
use tabswitcher_core::layout::{KeyMap, Lang};

const SEED: u64 = 0x7AB5_1C4E;
const DICT_N: usize = 450;
const HELD_N: usize = 175;
const DICT_RANKS: std::ops::Range<usize> = 0..100_000;
const HELD_RANKS: std::ops::Range<usize> = 200_000..300_000;

/// Names, brands, abbreviations, slang, punctuation inside words, mixed case.
const HAND: &[(&str, &str, &str)] = &[
    ("en", "Ivan", "keep"),
    ("en", "Moscow", "keep"),
    ("en", "iPhone", "keep"),
    ("en", "macOS", "keep"),
    ("en", "GitHub", "keep"),
    ("en", "Kubernetes", "keep"),
    ("en", "PostgreSQL", "keep"),
    ("en", "TABswitcher", "keep"),
    ("en", "Xiaomi", "keep"),
    ("en", "Zhukov", "keep"),
    ("en", "NASA", "keep"),
    ("en", "e.g.", "keep"),
    ("en", "i.e.", "keep"),
    ("en", "U.S.", "keep"),
    ("en", "google.com", "keep"),
    ("en", "hello,", "keep"),
    ("en", "ok.", "keep"),
    ("en", "don't", "keep"),
    ("en", "rock'n'roll", "keep"),
    ("en", "well-known", "keep"),
    ("en", "brb", "keep"),
    ("en", "omg", "keep"),
    ("en", "ok", "keep"),
    ("en", "ns", "keep"),
    ("en", "it.", "keep"),
    ("en", "at.", "keep"),
    ("en", "vs.", "keep"),
    ("en", "hi,", "keep"),
    ("en", "me,", "keep"),
    ("en", "yes.", "keep"),
    ("en", "well,", "keep"),
    ("en", "I,", "keep"),
    ("en", "you;", "keep"),
    ("en", "[link]", "keep"),
    ("en", "main.rs", "keep"),
    ("en", "README.md", "keep"),
    ("en", "a.m.", "keep"),
    ("en", "etc.", "keep"),
    ("en", "Ph.D.", "keep"),
    ("en", "Node.js", "keep"),
    ("en", "Vue.js", "keep"),
    ("en", "next.js", "keep"),
    ("en", "socket.io", "keep"),
    ("en", "github.io", "keep"),
    ("en", "a.k.a.", "keep"),
    ("en", "P.S.", "keep"),
    ("en", "x.com", "keep"),
    ("en", "t.me", "keep"),
    ("en", "St.Petersburg", "keep"),
    ("en", "Ghbdtn", "switch"),
    ("en", "GHBDTN", "switch"),
    ("en", "Vjcrdf", "switch"),
    ("en", "cgfcb,j", "switch"),
    ("en", "gjufkeqcnf", "switch"),
    ("en", "'nj", "switch"),
    ("en", "dct[", "switch"),
    ("en", ";tyf", "switch"),
    ("en", "j,sxyj", "switch"),
    ("en", "nfr", "switch"),
    ("en", "rfr", "switch"),
    ("en", "xnj", "switch"),
    ("en", "Lfdfq", "switch"),
    ("en", "ytn", "switch"),
    ("en", "rjulf", "switch"),
    ("en", "pljhjdj", "switch"),
    ("ru", "Москва", "keep"),
    ("ru", "Яндекс", "keep"),
    ("ru", "Сбербанк", "keep"),
    ("ru", "щас", "keep"),
    ("ru", "чё", "keep"),
    ("ru", "кароч", "keep"),
    ("ru", "ГОСТ", "keep"),
    ("ru", "ООО", "keep"),
    ("ru", "кто-то", "keep"),
    ("ru", "т.е.", "keep"),
    ("ru", "ёжик", "keep"),
    ("ru", "Ёлка", "keep"),
    ("ru", "руддщ", "switch"),
    ("ru", "Руддщ", "switch"),
    ("ru", "цщкдв", "switch"),
    ("ru", "Пщщпду", "switch"),
    ("ru", "зкщоусе", "switch"),
    ("ru", "еуыештп", "switch"),
    ("ru", "рщц", "switch"),
    ("ru", "ершы", "switch"),
    ("ru", "щл", "switch"),
];

/// splitmix64: dependency-free and stable across Rust versions.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Indices of `range` in a seeded random order.
fn shuffled(range: std::ops::Range<usize>, state: &mut u64) -> Vec<usize> {
    let mut v: Vec<usize> = range.collect();
    for i in (1..v.len()).rev() {
        v.swap(i, (next(state) % (i as u64 + 1)) as usize);
    }
    v
}

fn lang_of(code: &str) -> Lang {
    if code == "en" { Lang::En } else { Lang::Ru }
}

fn code_of(lang: Lang) -> &'static str {
    if lang == Lang::En { "en" } else { "ru" }
}

pub fn run(corpus: &str, assets: &str, out: &str) {
    let km = KeyMap::us_russian();
    let dict = |l: Lang| {
        let p = Path::new(assets).join(format!("models/{}.dict.fst", code_of(l)));
        fst::Map::new(fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()
    };
    let (en_dict, ru_dict) = (dict(Lang::En), dict(Lang::Ru));
    let in_dict = |l: Lang, w: &str| match l {
        Lang::En => en_dict.contains_key(w),
        Lang::Ru => ru_dict.contains_key(w),
    };
    let mut tsv = String::new();
    let mut row = |l: Lang, typed: &str, label: &str, src: &str| {
        writeln!(tsv, "{}\t{typed}\t{label}\t{src}", code_of(l)).unwrap();
    };
    let mut state = SEED;
    for lang in &LANGS {
        let l = lang_of(lang.code);
        let text = fs::read_to_string(Path::new(corpus).join(format!("{}_full.txt", lang.code)))
            .unwrap_or_else(|e| panic!("{}: {e}", lang.code));
        let words = ranked(&text, lang);
        for (src, ranks, n) in [("dict", DICT_RANKS, DICT_N), ("held", HELD_RANKS, HELD_N)] {
            let picked = shuffled(ranks, &mut state)
                .into_iter()
                .map(|i| words[i].0.as_str())
                .filter(|w| {
                    src == "dict"
                        || !(in_dict(l, w) || in_dict(l.other(), &km.convert(w, l, l.other())))
                })
                .take(n);
            for w in picked {
                let wrong = km.convert(w, l, l.other());
                let label = if in_dict(l.other(), &wrong) {
                    "keep"
                } else {
                    "switch"
                };
                row(l, w, "keep", src);
                row(l.other(), &wrong, label, src);
            }
        }
        let p = Path::new(assets).join(format!("defaults/exceptions-{}.txt", lang.code));
        for w in fs::read_to_string(&p)
            .unwrap()
            .lines()
            .filter(|w| !w.is_empty())
        {
            row(l, w, "keep", "default");
        }
    }
    for &(code, typed, label) in HAND {
        let l = lang_of(code);
        assert!(
            label == "keep" || !in_dict(l, &typed.to_lowercase()),
            "{typed}: a dictionary word cannot be a switch row"
        );
        row(l, typed, label, "hand");
    }
    fs::write(out, &tsv).unwrap();
    println!("{} rows -> {out}", tsv.lines().count());
}
