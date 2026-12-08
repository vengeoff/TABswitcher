//! Self-learning user data: exceptions, autoreplace, learned words, per-app language prior.

use crate::detect::{Detector, Evidence, LEARNED_K};
use crate::engine::LearnSink;
use crate::io;
use crate::layout::Lang;
use crate::store::Data;
use std::collections::{BTreeSet, HashMap};
use std::ops::Bound;

pub const LEARNED_CAP: usize = 50_000;
/// Memory-only candidates; once full, new unknown words are not tracked.
const PENDING_CAP: usize = 10_000;
const MIN_CHARS: usize = 2;
const MAX_CHARS: usize = 24;

pub struct UserData {
    exceptions: BTreeSet<String>,
    autoreplace: HashMap<String, String>,
    /// Per language, indexed by `ix`: lookups by `&str` without allocating.
    learned: [HashMap<String, u32>; 2],
    pending: [HashMap<String, u32>; 2],
    /// (en count, ru count)
    app_prior: HashMap<String, (u32, u32)>,
    learning: bool,
    dirty: bool,
    dict: Detector,
}

/// Privacy filter for anything persisted: bounded length, letters of `lang` only.
fn storable(w: &str, lang: Lang) -> bool {
    (MIN_CHARS..=MAX_CHARS).contains(&w.chars().count())
        && w.chars().all(|c| match lang {
            Lang::En => c.is_ascii_lowercase(),
            Lang::Ru => ('а'..='я').contains(&c) || c == 'ё',
        })
}

fn ix(l: Lang) -> usize {
    l as usize
}

impl UserData {
    /// Loaded rows go through the same rules as live ones; non-conforming rows are skipped.
    pub fn from_data(d: &Data) -> UserData {
        let mut u = UserData {
            exceptions: d
                .exceptions
                .iter()
                .filter_map(|w| io::normalize_word(w).ok())
                .collect(),
            autoreplace: d.autoreplace.iter().cloned().collect(),
            learned: Default::default(),
            pending: Default::default(),
            app_prior: d
                .app_prior
                .iter()
                .map(|(a, e, r)| (a.clone(), (*e, *r)))
                .collect(),
            learning: d.settings.learning,
            dirty: false,
            dict: Detector::embedded(),
        };
        for (w, l, c) in &d.learned {
            let w = w.to_lowercase();
            if storable(&w, *l) && u.learned_len() < LEARNED_CAP {
                let slot = u.learned[ix(*l)].entry(w).or_insert(0);
                *slot = slot.saturating_add(*c);
            }
        }
        u
    }

    fn learned_len(&self) -> usize {
        self.learned.iter().map(HashMap::len).sum()
    }

    /// Replaces the user rows in `d`; `settings` and `warnings` stay as they are.
    pub fn write_into(&self, d: &mut Data) {
        d.exceptions = self.exceptions();
        d.autoreplace = self.autoreplace_pairs();
        d.learned = self.learned_rows();
        let mut ap: Vec<_> = self
            .app_prior
            .iter()
            .map(|(a, (e, r))| (a.clone(), *e, *r))
            .collect();
        ap.sort();
        d.app_prior = ap;
    }

    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    pub fn set_learning(&mut self, on: bool) {
        self.learning = on;
        if !on {
            self.pending.iter_mut().for_each(HashMap::clear);
        }
    }

    pub fn add_exception(&mut self, w: &str) -> Result<(), String> {
        let w = io::normalize_word(w)?;
        self.dirty |= self.exceptions.insert(w);
        Ok(())
    }

    pub fn remove_exception(&mut self, w: &str) {
        self.dirty |= self.exceptions.remove(&w.trim().to_lowercase());
    }

    pub fn set_autoreplace(&mut self, from: &str, to: &str) -> Result<(), String> {
        let (f, t) = io::normalize_pair(from, to)?;
        self.autoreplace.insert(f, t);
        self.dirty = true;
        Ok(())
    }

    pub fn remove_autoreplace(&mut self, from: &str) {
        self.dirty |= self
            .autoreplace
            .remove(&from.trim().to_lowercase())
            .is_some();
    }

    /// Also drops pending progress for the word.
    pub fn forget_learned(&mut self, word: &str, lang: Lang) {
        let w = word.trim().to_lowercase();
        self.pending[ix(lang)].remove(&w);
        self.dirty |= self.learned[ix(lang)].remove(&w).is_some();
    }

    pub fn clear_learned(&mut self) {
        self.pending.iter_mut().for_each(HashMap::clear);
        self.dirty |= self.learned_len() > 0;
        self.learned.iter_mut().for_each(HashMap::clear);
    }

    /// Sorted.
    pub fn exceptions(&self) -> Vec<String> {
        self.exceptions.iter().cloned().collect()
    }

    /// Sorted by `from`.
    pub fn autoreplace_pairs(&self) -> Vec<(String, String)> {
        let mut v: Vec<_> = self
            .autoreplace
            .iter()
            .map(|(f, t)| (f.clone(), t.clone()))
            .collect();
        v.sort();
        v
    }

    /// Sorted by (word, lang).
    pub fn learned_rows(&self) -> Vec<(String, Lang, u32)> {
        let mut v: Vec<_> = [Lang::En, Lang::Ru]
            .into_iter()
            .flat_map(|l| {
                self.learned[ix(l)]
                    .iter()
                    .map(move |(w, c)| (w.clone(), l, *c))
            })
            .collect();
        v.sort_by(|a, b| (&a.0, ix(a.1)).cmp(&(&b.0, ix(b.1))));
        v
    }

    /// Imports one list from its file format (`text`) with `io::merge` semantics. Learned rows
    /// go through the same privacy filter and cap as loaded ones; rows rejected there are
    /// reported with line 0 (the reader keeps no line numbers for parsed rows).
    pub fn import(&mut self, kind: io::Kind, text: &str, mode: io::Mode) -> io::Report {
        let report = match kind {
            io::Kind::Exceptions => {
                let (new, mut r) = io::read_words(text);
                let mut cur = self.exceptions();
                io::merge(&mut cur, new, String::clone, mode, &mut r);
                self.exceptions = cur.into_iter().collect();
                r
            }
            io::Kind::Autoreplace => {
                let (new, mut r) = io::read_pairs(text);
                let mut cur = self.autoreplace_pairs();
                io::merge(&mut cur, new, |p| p.0.clone(), mode, &mut r);
                self.autoreplace = cur.into_iter().collect();
                r
            }
            io::Kind::Learned => {
                let (rows, mut r) = io::read_learned(text);
                let mut new = Vec::new();
                for (w, l, c) in rows {
                    if storable(&w, l) {
                        new.push((w, l, c));
                    } else {
                        r.errors.push((
                            0,
                            format!(
                                "\"{w}\": must be {MIN_CHARS}-{MAX_CHARS} letters of its language"
                            ),
                        ));
                    }
                }
                let mut cur = self.learned_rows();
                io::merge(
                    &mut cur,
                    new,
                    |(w, l, _)| format!("{w} {}", ix(*l)),
                    mode,
                    &mut r,
                );
                if cur.len() > LEARNED_CAP {
                    // Only new rows can exceed the cap: they are appended after the existing ones.
                    let over = cur.len() - LEARNED_CAP;
                    cur.truncate(LEARNED_CAP);
                    r.added = r.added.saturating_sub(over);
                    r.errors.push((
                        0,
                        format!("{over} row(s) over the {LEARNED_CAP}-word limit"),
                    ));
                }
                self.learned = Default::default();
                for (w, l, c) in cur {
                    self.learned[ix(l)].insert(w, c);
                }
                r
            }
        };
        self.dirty = true;
        report
    }

    /// One list in its canonical file format.
    pub fn export(&self, kind: io::Kind) -> String {
        match kind {
            io::Kind::Exceptions => io::write_words(&self.exceptions()),
            io::Kind::Autoreplace => io::write_pairs(&self.autoreplace_pairs()),
            io::Kind::Learned => io::write_learned(&self.learned_rows()),
        }
    }

    fn add_learned(&mut self, word: &str, lang: Lang, n: u32) {
        if !self.learning || !storable(word, lang) {
            return;
        }
        if !self.learned[ix(lang)].contains_key(word) && self.learned_len() >= LEARNED_CAP {
            // Rare, so a linear scan is fine: lowest count, ties -> lexicographically largest key.
            let evict = [Lang::En, Lang::Ru]
                .into_iter()
                .flat_map(|l| self.learned[ix(l)].iter().map(move |(w, c)| (w, l, *c)))
                .min_by(|a, b| {
                    a.2.cmp(&b.2)
                        .then_with(|| (b.0, ix(b.1)).cmp(&(a.0, ix(a.1))))
                })
                .map(|(w, l, _)| (w.clone(), l));
            if let Some((w, l)) = evict {
                self.learned[ix(l)].remove(&w);
            }
        }
        let m = &mut self.learned[ix(lang)];
        match m.get_mut(word) {
            Some(c) => *c = c.saturating_add(n),
            None => {
                m.insert(word.to_string(), n);
            }
        }
        self.dirty = true;
    }
}

impl Evidence for UserData {
    fn is_exception(&self, w: &str) -> bool {
        self.exceptions.contains(w)
    }

    fn learned(&self, w: &str, lang: Lang) -> u32 {
        self.learned[ix(lang)].get(w).copied().unwrap_or(0)
    }

    fn app_prior(&self, app: &str, lang: Lang) -> f32 {
        let (en, ru) = self.app_prior.get(app).copied().unwrap_or((0, 0));
        let n = match lang {
            Lang::En => en,
            Lang::Ru => ru,
        };
        (n as u64 + 1) as f32 / (en as u64 + ru as u64 + 2) as f32
    }

    fn is_exception_prefix(&self, p: &str) -> bool {
        self.exceptions
            .range::<str, _>((Bound::Included(p), Bound::Unbounded))
            .next()
            .is_some_and(|e| e.starts_with(p))
    }
}

impl LearnSink for UserData {
    fn undo(&mut self, w: &str, lang: Lang) {
        self.add_learned(&w.to_lowercase(), lang, LEARNED_K / 2);
    }

    fn manual(&mut self, w: &str, lang: Lang) {
        self.add_learned(&w.to_lowercase(), lang, LEARNED_K / 2);
    }

    fn accepted(&mut self, w: &str, lang: Lang, app: &str) {
        if !self.learning {
            return;
        }
        if !self.app_prior.contains_key(app) {
            self.app_prior.insert(app.to_string(), (0, 0));
        }
        let e = self.app_prior.get_mut(app).expect("just inserted");
        let slot = match lang {
            Lang::En => &mut e.0,
            Lang::Ru => &mut e.1,
        };
        *slot = slot.saturating_add(1);
        self.dirty = true;
        let w = w.to_lowercase();
        if !storable(&w, lang)
            || self.learned[ix(lang)].contains_key(&w)
            || self.dict.is_dict_word(&w, lang)
        {
            return;
        }
        let pending_len = self.pending.iter().map(HashMap::len).sum::<usize>();
        let p = &mut self.pending[ix(lang)];
        let n = match p.get_mut(&w) {
            Some(n) => {
                *n += 1;
                *n
            }
            None if pending_len < PENDING_CAP => {
                p.insert(w.clone(), 1);
                1
            }
            None => return,
        };
        if n >= LEARNED_K {
            p.remove(&w);
            self.add_learned(&w, lang, LEARNED_K);
        }
    }

    fn autoreplace(&self, w: &str) -> Option<String> {
        self.autoreplace.get(&w.to_lowercase()).cloned()
    }
}

#[cfg(test)]
mod tests;
