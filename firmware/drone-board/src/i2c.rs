//! The I2C bus of the IMU (I2C0, 400 kHz), behind an async mutex so a bus scan and the control
//! loop can share it.

use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;
use esp_hal::Async;
use esp_hal::gpio::AnyPin;
use esp_hal::i2c::master::{Config, I2c, SoftwareTimeout};
use esp_hal::peripherals::I2C0;
use esp_hal::time::{Duration, Rate};
use static_cell::StaticCell;

use crate::board::BoardError;

/// First and last 7-bit addresses probed by [`scan`].
pub const SCAN_RANGE: core::ops::RangeInclusive<u8> = 0x08..=0x77;

/// The shared bus.
pub type I2cBus = Mutex<CriticalSectionRawMutex, I2c<'static, Async>>;
/// One user of the shared bus (implements `embedded_hal_async::i2c::I2c`).
pub type SharedI2c = I2cDevice<'static, CriticalSectionRawMutex, I2c<'static, Async>>;

static BUS: StaticCell<I2cBus> = StaticCell::new();

/// Configure I2C0 on the board's SDA and SCL pins.
///
/// # Errors
///
/// [`BoardError::I2c`] if the clock configuration is rejected or the bus was already taken.
pub fn init(
    i2c0: I2C0<'static>,
    sda: AnyPin<'static>,
    scl: AnyPin<'static>,
) -> Result<&'static I2cBus, BoardError> {
    let config = Config::default()
        .with_frequency(Rate::from_hz(drone_params::IMU_I2C_HZ))
        // a stuck bus must not hang the control loop: a missed read is an IMU fault the core handles
        .with_software_timeout(SoftwareTimeout::Transaction(Duration::from_millis(5)));
    let i2c = I2c::new(i2c0, config)
        .map_err(|_| BoardError::I2c)?
        .with_sda(sda)
        .with_scl(scl)
        .into_async();
    BUS.try_init(Mutex::new(i2c)).map(|b| &*b).ok_or(BoardError::I2c)
}

/// A device handle on the shared bus.
pub fn device(bus: &'static I2cBus) -> SharedI2c {
    I2cDevice::new(bus)
}

/// Probe every address in [`SCAN_RANGE`] and report the ones that answer. Returns how many did.
pub async fn scan(bus: &I2cBus, mut found: impl FnMut(u8)) -> usize {
    let mut count = 0;
    for addr in SCAN_RANGE {
        let ack = {
            let mut i2c = bus.lock().await;
            i2c.write_async(addr, &[]).await.is_ok()
        };
        if ack {
            found(addr);
            count += 1;
        }
    }
    count
}
