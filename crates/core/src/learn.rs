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
    learned: HashMap<(String, Lang), u32>,
    pending: HashMap<(String, Lang), u32>,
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

/// Sort key: `Lang` has no `Ord`.
fn lang_key(l: Lang) -> bool {
    l == Lang::Ru
}

impl UserData {
    pub fn from_data(d: &Data) -> UserData {
        UserData {
            exceptions: d.exceptions.iter().cloned().collect(),
            autoreplace: d.autoreplace.iter().cloned().collect(),
            learned: d
                .learned
                .iter()
                .map(|(w, l, c)| ((w.clone(), *l), *c))
                .collect(),
            pending: HashMap::new(),
            app_prior: d
                .app_prior
                .iter()
                .map(|(a, e, r)| (a.clone(), (*e, *r)))
                .collect(),
            learning: d.settings.learning,
            dirty: false,
            dict: Detector::embedded(),
        }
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
            self.pending.clear();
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
        let key = (word.trim().to_lowercase(), lang);
        self.pending.remove(&key);
        self.dirty |= self.learned.remove(&key).is_some();
    }

    pub fn clear_learned(&mut self) {
        self.pending.clear();
        self.dirty |= !self.learned.is_empty();
        self.learned.clear();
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
        let mut v: Vec<_> = self
            .learned
            .iter()
            .map(|((w, l), c)| (w.clone(), *l, *c))
            .collect();
        v.sort_by(|a, b| (&a.0, lang_key(a.1)).cmp(&(&b.0, lang_key(b.1))));
        v
    }

    fn add_learned(&mut self, word: &str, lang: Lang, n: u32) {
        if !self.learning || !storable(word, lang) {
            return;
        }
        let key = (word.to_string(), lang);
        if !self.learned.contains_key(&key) && self.learned.len() >= LEARNED_CAP {
            // Rare, so a linear scan is fine: lowest count, ties -> lexicographically largest key.
            let evict = self
                .learned
                .iter()
                .min_by(|a, b| {
                    a.1.cmp(b.1)
                        .then_with(|| (&b.0.0, lang_key(b.0.1)).cmp(&(&a.0.0, lang_key(a.0.1))))
                })
                .map(|(k, _)| k.clone());
            if let Some(k) = evict {
                self.learned.remove(&k);
            }
        }
        let c = self.learned.entry(key).or_insert(0);
        *c = c.saturating_add(n);
        self.dirty = true;
    }
}

impl Evidence for UserData {
    fn is_exception(&self, w: &str) -> bool {
        self.exceptions.contains(w)
    }

    fn learned(&self, w: &str, lang: Lang) -> u32 {
        self.learned
            .get(&(w.to_string(), lang))
            .copied()
            .unwrap_or(0)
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
        let e = self.app_prior.entry(app.to_string()).or_insert((0, 0));
        let slot = match lang {
            Lang::En => &mut e.0,
            Lang::Ru => &mut e.1,
        };
        *slot = slot.saturating_add(1);
        self.dirty = true;
        let w = w.to_lowercase();
        if !storable(&w, lang) || self.dict.is_dict_word(&w, lang) {
            return;
        }
        let key = (w, lang);
        if self.pending.len() >= PENDING_CAP && !self.pending.contains_key(&key) {
            return;
        }
        let n = self.pending.entry(key.clone()).or_insert(0);
        *n += 1;
        if *n >= LEARNED_K {
            self.pending.remove(&key);
            self.add_learned(&key.0, lang, LEARNED_K);
        }
    }

    fn autoreplace(&self, w: &str) -> Option<String> {
        self.autoreplace.get(&w.to_lowercase()).cloned()
    }
}

#[cfg(test)]
mod tests;
