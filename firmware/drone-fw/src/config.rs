//! Plumbing numbers of the binary. Anything the simulator also needs lives in `drone_params`.

/// Reclaimed bootloader RAM given to the heap (the ESP32-S3's `dram2_seg` is 73744 bytes).
pub const HEAP_RECLAIMED_BYTES: usize = 72 * 1024;
/// Heap taken from normal RAM on top of that. The radio is the only user.
pub const HEAP_MAIN_BYTES: usize = 48 * 1024;
/// Stations allowed on the access point: one ground station, one spare.
pub const AP_MAX_CLIENTS: u16 = 2;
/// Network prefix of the access point.
pub const AP_PREFIX: u8 = 24;
/// DHCP pool: last octet, first and last.
pub const DHCP_POOL: (u8, u8) = (2, 9);
/// DHCP lease.
pub const DHCP_LEASE_SECS: u32 = 3600;
/// The battery is sampled every this many control ticks.
pub const BATTERY_EVERY_TICKS: u32 = drone_params::LOOP_HZ / 10;
/// Loop timing is logged this often.
pub const TIMING_LOG_EVERY_S: u64 = 30;
/// Readings under this are a floating pin, not a battery: reported as "not measured".
pub const BATTERY_PRESENT_MV: u16 = 2500;
