//! Manual smoke test: runs the service in the foreground and prints its events.
//! `cargo run -p tabswitcher-mac --example tap [store dir]` (default: the app's data dir).

use core_foundation::runloop::CFRunLoop;
use std::path::PathBuf;
use tabswitcher::Service;
use tabswitcher::permissions::{
    has_accessibility, has_input_monitoring, request_accessibility, request_input_monitoring,
};
use tabswitcher_core::store::Store;

fn main() {
    println!(
        "accessibility: {}, input monitoring: {}",
        has_accessibility(),
        has_input_monitoring()
    );
    if !has_accessibility() {
        request_accessibility();
    }
    if !has_input_monitoring() {
        request_input_monitoring();
    }
    let dir = std::env::args()
        .nth(1)
        .map_or_else(Store::default_dir, PathBuf::from);
    let svc = match Service::start(dir.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("start failed: {e}");
            std::process::exit(1);
        }
    };
    svc.set_listener(Box::new(|e| println!("{e:?}")));
    println!("running with {}; Ctrl-C to quit", dir.display());
    // Layout switches are dispatched to the main queue: keep the main run loop running.
    CFRunLoop::run_current();
}
