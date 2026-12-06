//! Persistent user data: plain TOML/TXT/CSV files, written atomically.

use crate::io;
use crate::layout::Lang;
use crate::settings::Settings;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_EXCEPTIONS_EN: &str = include_str!("../../../assets/defaults/exceptions-en.txt");
const DEFAULT_EXCEPTIONS_RU: &str = include_str!("../../../assets/defaults/exceptions-ru.txt");

#[derive(Clone, Debug, PartialEq)]
pub struct Data {
    pub settings: Settings,
    pub exceptions: Vec<String>,
    pub autoreplace: Vec<(String, String)>,
    pub learned: Vec<(String, Lang, u32)>,
    /// (app bundle id, en count, ru count)
    pub app_prior: Vec<(String, u32, u32)>,
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Store {
        Store { dir }
    }

    pub fn default_dir() -> PathBuf {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        home.join("Library/Application Support/TABswitcher")
    }

    /// Missing dir/files give defaults. A file that cannot be parsed as a whole is moved to
    /// `<name>.corrupt-<unix ts>` and defaults are used. Bad CSV/TXT rows are skipped.
    pub fn load(&self) -> std::io::Result<Data> {
        let settings = match self.read("settings.toml")? {
            Some(t) => toml::from_str(&t).unwrap_or_else(|_| {
                self.quarantine("settings.toml");
                Settings::default()
            }),
            None => Settings::default(),
        };
        let exceptions = match self.read("exceptions.txt")? {
            Some(t) => io::read_words(&t).0,
            None => {
                let merged = format!("{DEFAULT_EXCEPTIONS_EN}\n{DEFAULT_EXCEPTIONS_RU}");
                let mut words = io::read_words(&merged).0;
                words.sort_unstable();
                self.write("exceptions.txt", &io::write_words(&words))?;
                words
            }
        };
        let autoreplace = self
            .read("autoreplace.csv")?
            .map(|t| io::read_pairs(&t).0)
            .unwrap_or_default();
        let learned = self
            .read("learned.csv")?
            .map(|t| io::read_learned(&t).0)
            .unwrap_or_default();
        let app_prior = self
            .read("app_prior.csv")?
            .map(|t| io::read_app_prior(&t).0)
            .unwrap_or_default();
        Ok(Data {
            settings,
            exceptions,
            autoreplace,
            learned,
            app_prior,
        })
    }

    /// Each file is written atomically (temp file in the same dir, then rename).
    pub fn save(&self, d: &Data) -> std::io::Result<()> {
        let settings = toml::to_string_pretty(&d.settings).map_err(std::io::Error::other)?;
        self.write("settings.toml", &settings)?;
        self.write("exceptions.txt", &io::write_words(&d.exceptions))?;
        self.write("autoreplace.csv", &io::write_pairs(&d.autoreplace))?;
        self.write("learned.csv", &io::write_learned(&d.learned))?;
        self.write("app_prior.csv", &io::write_app_prior(&d.app_prior))
    }

    /// None if the file is missing; invalid UTF-8 quarantines the file and gives None.
    fn read(&self, name: &str) -> std::io::Result<Option<String>> {
        match fs::read_to_string(self.dir.join(name)) {
            Ok(t) => Ok(Some(t)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                self.quarantine(name);
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }

    fn quarantine(&self, name: &str) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // Best effort: if the rename fails the next save overwrites the bad file anyway.
        let _ = fs::rename(
            self.dir.join(name),
            self.dir.join(format!("{name}.corrupt-{ts}")),
        );
    }

    fn write(&self, name: &str, text: &str) -> std::io::Result<()> {
        write_atomic(&self.dir, name, text)
    }
}

fn write_atomic(dir: &Path, name: &str, text: &str) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{name}.tmp-{}", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    fs::rename(&tmp, dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn tmp() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("tabswitcher-test-{}-{n}", std::process::id()))
    }

    fn s(x: &str) -> String {
        x.to_string()
    }

    #[test]
    fn first_run_seeds_exceptions() {
        let dir = tmp();
        let st = Store::new(dir.clone());
        let d = st.load().unwrap();
        assert_eq!(d.settings, Settings::default());
        assert!(d.exceptions.contains(&s("ssh")));
        assert!(d.exceptions.windows(2).all(|w| w[0] < w[1]));
        assert!(dir.join("exceptions.txt").exists());
        assert!(d.autoreplace.is_empty() && d.learned.is_empty() && d.app_prior.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn roundtrip_and_empty_exceptions_respected() {
        let dir = tmp();
        let st = Store::new(dir.clone());
        let d = Data {
            settings: Settings {
                sound: true,
                ..Settings::default()
            },
            exceptions: vec![],
            autoreplace: vec![(s("a"), s("b"))],
            learned: vec![(s("hello"), Lang::En, 2)],
            app_prior: vec![(s("com.x"), 1, 2)],
        };
        st.save(&d).unwrap();
        assert_eq!(st.load().unwrap(), d);
        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert!(
            names.iter().all(|n| !n.to_string_lossy().contains("tmp")),
            "{names:?}"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn settings_unknown_and_missing_keys() {
        let dir = tmp();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.toml"), "sound = true\nfuture_key = 1\n").unwrap();
        let d = Store::new(dir.clone()).load().unwrap();
        assert!(d.settings.sound && d.settings.enabled);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn corrupt_files_are_renamed_and_defaults_used() {
        let dir = tmp();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.toml"), "this is = = not toml").unwrap();
        fs::write(dir.join("learned.csv"), [0xff, 0xfe, 0x00]).unwrap();
        fs::write(dir.join("exceptions.txt"), "ok\n").unwrap();
        let d = Store::new(dir.clone()).load().unwrap();
        assert_eq!(d.settings, Settings::default());
        assert!(d.learned.is_empty());
        assert_eq!(d.exceptions, vec![s("ok")]);
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into())
            .collect();
        assert!(
            names
                .iter()
                .any(|n| n.starts_with("settings.toml.corrupt-")),
            "{names:?}"
        );
        assert!(
            names.iter().any(|n| n.starts_with("learned.csv.corrupt-")),
            "{names:?}"
        );
        assert!(!dir.join("settings.toml").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bad_csv_rows_are_skipped_not_fatal() {
        let dir = tmp();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("learned.csv"),
            "word,lang,count\nok,en,1\nbad,xx,1\n",
        )
        .unwrap();
        let d = Store::new(dir.clone()).load().unwrap();
        assert_eq!(d.learned, vec![(s("ok"), Lang::En, 1)]);
        assert!(
            fs::read_dir(&dir).unwrap().all(|e| !e
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains("corrupt"))
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
