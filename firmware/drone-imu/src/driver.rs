//! MPU-6xxx over `embedded-hal-async` I2C.

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c;

use crate::regs;

/// Which chip answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// InvenSense MPU-6050: what Espressif's ESP-Drone carries.
    Mpu6050,
    /// MPU-6500.
    Mpu6500,
    /// MPU-9250 (the magnetometer is not used).
    Mpu9250,
    /// MPU-9255.
    Mpu9255,
}

impl Chip {
    /// From the WHO_AM_I register.
    pub const fn from_who_am_i(v: u8) -> Option<Self> {
        match v {
            0x68 => Some(Self::Mpu6050),
            0x70 => Some(Self::Mpu6500),
            0x71 => Some(Self::Mpu9250),
            0x73 => Some(Self::Mpu9255),
            _ => None,
        }
    }

    /// Human name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mpu6050 => "MPU6050",
            Self::Mpu6500 => "MPU6500",
            Self::Mpu9250 => "MPU9250",
            Self::Mpu9255 => "MPU9255",
        }
    }

    /// Has the separate accel DLPF register (0x1D).
    pub const fn has_accel_config2(self) -> bool {
        !matches!(self, Self::Mpu6050)
    }
}

/// Driver error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    /// Bus error (no ACK: wrong address, wrong pins, no pull-ups).
    Bus(E),
    /// Something answered, but not an MPU-6xxx (the value read).
    UnknownChip(u8),
}

/// Full-scale and filter configuration (register codes, see `drone_params`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// ACCEL_CONFIG FS code.
    pub accel_fs: u8,
    /// GYRO_CONFIG FS code.
    pub gyro_fs: u8,
    /// DLPF code for gyro and accel.
    pub dlpf: u8,
    /// Output rate = 1 kHz / (1 + div).
    pub sample_div: u8,
}

impl Config {
    /// What the simulator assumes (params.toml).
    pub const DRONE: Self = Self {
        accel_fs: drone_params::IMU_ACCEL_FS,
        gyro_fs: drone_params::IMU_GYRO_FS,
        dlpf: drone_params::IMU_DLPF,
        sample_div: drone_params::IMU_SAMPLE_DIV,
    };
}

/// One reading, raw counts, chip frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RawSample {
    /// Accelerometer.
    pub accel: [i16; 3],
    /// Gyro.
    pub gyro: [i16; 3],
    /// Die temperature (raw).
    pub temp: i16,
}

/// The driver.
pub struct Mpu6x<I> {
    i2c: I,
    addr: u8,
    chip: Chip,
}

impl<I: I2c> Mpu6x<I> {
    /// Read WHO_AM_I at `addr` and identify the chip.
    ///
    /// # Errors
    ///
    /// [`Error::Bus`] if nothing ACKs, [`Error::UnknownChip`] for a foreign WHO_AM_I.
    pub async fn probe(mut i2c: I, addr: u8) -> Result<Self, Error<I::Error>> {
        let mut who = [0u8];
        i2c.write_read(addr, &[regs::WHO_AM_I], &mut who)
            .await
            .map_err(Error::Bus)?;
        match Chip::from_who_am_i(who[0]) {
            Some(chip) => Ok(Self { i2c, addr, chip }),
            None => Err(Error::UnknownChip(who[0])),
        }
    }

    /// The identified chip.
    pub fn chip(&self) -> Chip {
        self.chip
    }

    async fn write(&mut self, reg: u8, v: u8) -> Result<(), Error<I::Error>> {
        self.i2c.write(self.addr, &[reg, v]).await.map_err(Error::Bus)
    }

    /// Reset, wake on the PLL clock, set rate, ranges and low-pass filters.
    ///
    /// # Errors
    ///
    /// [`Error::Bus`] on any failed write.
    pub async fn init(&mut self, cfg: Config, delay: &mut impl DelayNs) -> Result<(), Error<I::Error>> {
        self.write(regs::PWR_MGMT_1, regs::RESET).await?;
        delay.delay_ms(100).await;
        self.write(regs::PWR_MGMT_1, regs::CLK_PLL).await?;
        self.write(regs::PWR_MGMT_2, 0).await?;
        self.write(regs::SMPLRT_DIV, cfg.sample_div).await?;
        self.write(regs::CONFIG, cfg.dlpf & 0x07).await?;
        self.write(regs::GYRO_CONFIG, (cfg.gyro_fs & 0x03) << 3).await?;
        self.write(regs::ACCEL_CONFIG, (cfg.accel_fs & 0x03) << 3).await?;
        if self.chip.has_accel_config2() {
            self.write(regs::ACCEL_CONFIG2, cfg.dlpf & 0x07).await?;
        }
        delay.delay_ms(20).await;
        Ok(())
    }

    /// Burst-read accel, temperature and gyro (14 bytes from ACCEL_XOUT_H).
    ///
    /// # Errors
    ///
    /// [`Error::Bus`] if the transfer fails.
    pub async fn read(&mut self) -> Result<RawSample, Error<I::Error>> {
        let mut b = [0u8; 14];
        self.i2c
            .write_read(self.addr, &[regs::ACCEL_XOUT_H], &mut b)
            .await
            .map_err(Error::Bus)?;
        Ok(decode(&b))
    }
}

/// Big-endian burst to sample.
pub fn decode(b: &[u8; 14]) -> RawSample {
    let w = |i: usize| i16::from_be_bytes([b[i], b[i + 1]]);
    RawSample {
        accel: [w(0), w(2), w(4)],
        temp: w(6),
        gyro: [w(8), w(10), w(12)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_burst_in_register_order() {
        let b = [
            0x10, 0x00, 0xFF, 0xFF, 0x00, 0x02, 0x01, 0x00, 0x00, 0x64, 0x80, 0x00, 0x7F, 0xFF,
        ];
        let s = decode(&b);
        assert_eq!(s.accel, [4096, -1, 2]);
        assert_eq!(s.temp, 256);
        assert_eq!(s.gyro, [100, i16::MIN, i16::MAX]);
    }

    #[test]
    fn identifies_the_family() {
        assert_eq!(Chip::from_who_am_i(0x68), Some(Chip::Mpu6050));
        assert_eq!(Chip::from_who_am_i(0x71).map(Chip::name), Some("MPU9250"));
        assert_eq!(Chip::from_who_am_i(0x00), None);
        assert!(!Chip::Mpu6050.has_accel_config2() && Chip::Mpu6500.has_accel_config2());
    }
}
