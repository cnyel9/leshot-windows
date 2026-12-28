// Stub LeShot pengganti shared WinRust: spawn thread biasa.
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn spawn<F: FnOnce() + Send + 'static>(f: F) -> bool {
    std::thread::spawn(f);
    true
}

pub(crate) fn spawn_one<F: FnOnce() + Send + 'static>(busy: &'static AtomicBool, f: F) {
    if busy.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        f();
        busy.store(false, Ordering::SeqCst);
    });
}
