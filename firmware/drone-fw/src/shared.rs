//! What the tasks share: the core behind a short critical section.

use core::cell::RefCell;

use drone_core::Core;
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;

/// The flight controller, shared by the control and link tasks.
pub type SharedCore = Mutex<CriticalSectionRawMutex, RefCell<Core>>;

/// Run `f` with the core locked. Keep `f` short and synchronous.
pub fn with_core<R>(core: &SharedCore, f: impl FnOnce(&mut Core) -> R) -> R {
    core.lock(|cell| f(&mut cell.borrow_mut()))
}

/// Milliseconds since boot (the core's clock; it wraps after 49 days and the core uses wrapping math).
pub fn now_ms() -> u32 {
    embassy_time::Instant::now().as_millis() as u32
}
