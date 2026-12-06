//! `Service`: loads the store, builds the engine, runs the event tap, saves user data.

use crate::hotkey::Hotkeys;
use crate::input_source::{Sources, main_async};
use crate::tap;
use core_foundation::runloop::CFRunLoop;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tabswitcher_core::detect::{Detector, Evidence};
use tabswitcher_core::engine::{Engine, LearnSink};
use tabswitcher_core::layout::{KeyMap, Lang};
use tabswitcher_core::learn::UserData;
use tabswitcher_core::settings::Settings;
use tabswitcher_core::store::{Data, Store};

const SAVE_EVERY: Duration = Duration::from_secs(30);
const NO_LAYOUT: u8 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A switch (automatic or convert-last) replaced `from` with `to`, now typed in `lang`.
    Switched {
        from: String,
        to: String,
        lang: Lang,
    },
    /// The current input source became EN or RU.
    Layout(Lang),
    Paused(bool),
}

#[derive(Debug)]
pub enum ServiceError {
    /// A required keyboard layout is missing or unreadable.
    Layout(String),
    Store(std::io::Error),
    /// The event tap could not be created: Accessibility / Input Monitoring not granted.
    Tap,
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceError::Layout(m) => f.write_str(m),
            ServiceError::Store(e) => write!(f, "cannot load user data: {e}"),
            ServiceError::Tap => f.write_str(
                "cannot create the event tap: allow TABswitcher in System Settings > \
                 Privacy & Security > Accessibility and Input Monitoring",
            ),
        }
    }
}

impl std::error::Error for ServiceError {}

/// Called on the tap thread or the main thread; must return quickly.
pub type Listener = Box<dyn Fn(Event) + Send + Sync>;

/// The engine's view of the shared user data, locked per call.
struct SharedUser(Arc<Mutex<UserData>>);

impl SharedUser {
    fn get(&self) -> MutexGuard<'_, UserData> {
        self.0.lock().unwrap()
    }
}

impl Evidence for SharedUser {
    fn is_exception(&self, w: &str) -> bool {
        self.get().is_exception(w)
    }
    fn learned(&self, w: &str, lang: Lang) -> u32 {
        self.get().learned(w, lang)
    }
    fn app_prior(&self, app: &str, lang: Lang) -> f32 {
        self.get().app_prior(app, lang)
    }
    fn is_exception_prefix(&self, p: &str) -> bool {
        self.get().is_exception_prefix(p)
    }
}

impl LearnSink for SharedUser {
    fn undo(&mut self, w: &str, lang: Lang) {
        self.get().undo(w, lang)
    }
    fn manual(&mut self, w: &str, lang: Lang) {
        self.get().manual(w, lang)
    }
    fn accepted(&mut self, w: &str, lang: Lang, app: &str) {
        self.get().accepted(w, lang, app)
    }
    fn autoreplace(&self, w: &str) -> Option<String> {
        self.get().autoreplace(w)
    }
}

/// State shared by the service, the tap thread, the saver and selection workers.
/// Lock order: settings, engine, user (hotkeys and store are leaves).
pub(crate) struct Inner {
    settings: Mutex<Settings>,
    pub engine: Mutex<Engine>,
    user: Arc<Mutex<UserData>>,
    pub hotkeys: Mutex<Hotkeys>,
    pub delay_us: AtomicU32,
    /// For the tap (repost chars) and convert-selection; the engine owns its own copy.
    pub keymap: KeyMap,
    pub detector: Detector,
    sources: Sources,
    layout: AtomicU8,
    listener: RwLock<Option<Listener>>,
    store: Mutex<Store>,
    save_failed: AtomicBool,
    pub selecting: AtomicBool,
}

impl Inner {
    /// Cached current layout; None when the input source is neither EN nor RU.
    pub fn layout(&self) -> Option<Lang> {
        match self.layout.load(Relaxed) {
            0 => Some(Lang::En),
            1 => Some(Lang::Ru),
            _ => None,
        }
    }

    fn set_layout(&self, l: Option<Lang>) {
        let code = l.map_or(NO_LAYOUT, |l| l as u8);
        if self.layout.swap(code, Relaxed) != code
            && let Some(l) = l
        {
            self.emit(Event::Layout(l));
        }
    }

    /// Main thread only (TIS).
    pub fn refresh_layout(&self) {
        self.set_layout(self.sources.current());
    }

    /// `refresh_layout` on the main queue, for the tap thread.
    pub fn refresh_layout_async(self: &Arc<Self>) {
        extern "C" fn run(ctx: *mut c_void) {
            // SAFETY: ctx is the Arc leaked below, reclaimed exactly once.
            let inner = unsafe { Arc::from_raw(ctx as *const Inner) };
            inner.refresh_layout();
        }
        main_async(Arc::into_raw(self.clone()) as *mut c_void, run);
    }

    /// Updates the cache now (engine contract) and switches the system layout on the main queue.
    pub fn switch_layout(&self, l: Lang) {
        self.set_layout(Some(l));
        self.sources.get(l).select_async();
    }

    pub fn emit(&self, e: Event) {
        if let Some(f) = &*self.listener.read().unwrap() {
            f(e);
        }
    }

    fn update(&self, f: impl FnOnce(&mut Settings)) {
        let mut s = self.settings.lock().unwrap();
        let was = s.enabled;
        f(&mut s);
        *self.hotkeys.lock().unwrap() = Hotkeys::from_settings(&s);
        self.delay_us.store(s.key_delay_us, Relaxed);
        self.engine.lock().unwrap().set_settings(s.clone());
        self.user.lock().unwrap().set_learning(s.learning);
        let now = s.enabled;
        drop(s);
        if was != now {
            self.emit(Event::Paused(!now));
        }
    }

    /// Pause hotkey: flips `enabled` and persists it off the tap thread.
    pub fn toggle_pause(self: &Arc<Self>) {
        self.update(|s| s.enabled = !s.enabled);
        let inner = self.clone();
        thread::spawn(move || inner.save(true));
    }

    /// Writes everything if `force` or the user data changed (or the last write failed).
    fn save(&self, force: bool) -> std::io::Result<()> {
        let store = self.store.lock().unwrap();
        let mut d = Data {
            settings: self.settings.lock().unwrap().clone(),
            exceptions: Vec::new(),
            autoreplace: Vec::new(),
            learned: Vec::new(),
            app_prior: Vec::new(),
            warnings: Vec::new(),
        };
        {
            let mut u = self.user.lock().unwrap();
            let dirty = u.take_dirty() | self.save_failed.swap(false, Relaxed);
            if !dirty && !force {
                return Ok(());
            }
            u.write_into(&mut d);
        }
        let r = store.save(&d);
        if r.is_err() {
            self.save_failed.store(true, Relaxed);
        }
        r
    }
}

struct Threads {
    run_loop: CFRunLoop,
    tap: JoinHandle<()>,
    stop_saver: mpsc::Sender<()>,
    saver: JoinHandle<()>,
}

pub struct Service {
    inner: Arc<Inner>,
    threads: Mutex<Option<Threads>>,
}

impl Service {
    /// Loads user data from `store_dir`, builds the key map from the enabled EN/RU layouts and
    /// starts the event tap on its own thread. Call it on the main thread (it uses TIS, which
    /// must stay on one thread), and keep the main run loop running: layout switches and
    /// layout-change notifications are handled there.
    pub fn start(store_dir: PathBuf) -> Result<Service, ServiceError> {
        let sources = Sources::find().map_err(ServiceError::Layout)?;
        let (km_engine, keymap) = (
            sources.keymap().map_err(ServiceError::Layout)?,
            sources.keymap().map_err(ServiceError::Layout)?,
        );
        let store = Store::new(store_dir);
        let data = store.load().map_err(ServiceError::Store)?;
        let user = Arc::new(Mutex::new(UserData::from_data(&data)));
        let s = data.settings;
        let engine = Engine::new(
            km_engine,
            Detector::embedded(),
            s.clone(),
            Box::new(SharedUser(user.clone())),
        );
        let inner = Arc::new(Inner {
            hotkeys: Mutex::new(Hotkeys::from_settings(&s)),
            delay_us: AtomicU32::new(s.key_delay_us),
            settings: Mutex::new(s),
            engine: Mutex::new(engine),
            user,
            keymap,
            detector: Detector::embedded(),
            sources,
            layout: AtomicU8::new(NO_LAYOUT),
            listener: RwLock::new(None),
            store: Mutex::new(store),
            save_failed: AtomicBool::new(false),
            selecting: AtomicBool::new(false),
        });
        inner.refresh_layout();
        let (run_loop, tap) = tap::spawn(inner.clone())?;
        let (stop_saver, rx) = mpsc::channel::<()>();
        let i = inner.clone();
        let saver = thread::spawn(move || {
            while rx.recv_timeout(SAVE_EVERY) == Err(RecvTimeoutError::Timeout) {
                // A failed write is retried next time (save_failed).
                let _ = i.save(false);
            }
        });
        Ok(Service {
            inner,
            threads: Mutex::new(Some(Threads {
                run_loop,
                tap,
                stop_saver,
                saver,
            })),
        })
    }

    /// Stops the tap and the saver, then saves. Idempotent.
    pub fn stop(&self) -> std::io::Result<()> {
        if let Some(Threads {
            run_loop,
            tap,
            stop_saver,
            saver,
        }) = self.threads.lock().unwrap().take()
        {
            // Repeated: a stop sent before the loop starts running is lost.
            while !tap.is_finished() {
                run_loop.stop();
                thread::sleep(Duration::from_millis(5));
            }
            let _ = tap.join();
            drop(stop_saver);
            let _ = saver.join();
        }
        self.inner.engine.lock().unwrap().on_reset();
        self.inner.save(false)
    }

    pub fn settings(&self) -> Settings {
        self.inner.settings.lock().unwrap().clone()
    }

    /// Applies `s` to the engine and hotkeys and writes it to disk.
    pub fn set_settings(&self, s: Settings) -> std::io::Result<()> {
        self.inner.update(|cur| *cur = s);
        self.inner.save(true)
    }

    /// Shared with the engine. Lock it only briefly: the tap waits on it.
    pub fn user(&self) -> Arc<Mutex<UserData>> {
        self.inner.user.clone()
    }

    pub fn save_now(&self) -> std::io::Result<()> {
        self.inner.save(true)
    }

    pub fn set_listener(&self, f: Listener) {
        *self.inner.listener.write().unwrap() = Some(f);
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live system: needs the permissions and both layouts. The tap is live for a moment.
    #[test]
    #[ignore]
    fn service_starts_and_stops() {
        let dir = std::env::temp_dir().join(format!("tabswitcher-svc-{}", std::process::id()));
        let svc = Service::start(dir.clone()).unwrap();
        println!("layout: {:?}", svc.inner.layout());
        assert!(svc.inner.layout().is_some());
        thread::sleep(Duration::from_millis(300));
        let mut s = svc.settings();
        s.sound = true;
        svc.set_settings(s).unwrap();
        svc.stop().unwrap();
        svc.stop().unwrap();
        let saved = Store::new(dir.clone()).load().unwrap();
        assert!(saved.settings.sound);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
