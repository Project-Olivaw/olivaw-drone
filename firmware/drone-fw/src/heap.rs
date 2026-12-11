//! The heap (esp-alloc). esp-radio is its only user: Wi-Fi driver buffers, its tasks and queues.
//! Everything of ours is static.

use crate::config::{HEAP_MAIN_BYTES, HEAP_RECLAIMED_BYTES};

/// Register the heap. Call once, right after `esp_hal::init`.
pub fn init() {
    #[allow(unsafe_code)]
    {
        esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: HEAP_RECLAIMED_BYTES);
        esp_alloc::heap_allocator!(size: HEAP_MAIN_BYTES);
    }
}

/// Free and used heap bytes.
pub fn stats() -> (u32, u32) {
    let free = u32::try_from(esp_alloc::HEAP.free()).unwrap_or(u32::MAX);
    let used = u32::try_from(esp_alloc::HEAP.used()).unwrap_or(u32::MAX);
    (free, used)
}
