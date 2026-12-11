//! # drone-fw: Olivaw Drone firmware (ESP-Drone clone, ESP32-S3)
//!
//! A thin shell around [`drone_core::Core`]: `main` brings up the board, the scheduler, the IMU
//! and the radio, and spawns one task per concern (`tasks/`). Every decision (arming, failsafe,
//! the control law, the protocol) lives in the host-tested core.
//!
//! Not flown. See the status line in the repository README.

#![no_std]
#![no_main]

extern crate alloc;

mod config;
mod heap;
mod net;
mod shared;
mod tasks;

use core::cell::RefCell;

use drone_board::{BOARD_NAME, Board};
use drone_core::Core;
use drone_imu::{Config as ImuConfig, Mpu6x};
use embassy_executor::{SpawnError, SpawnToken, Spawner};
use embassy_sync::blocking_mutex::Mutex;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::rng::Rng;
use esp_hal::timer::timg::TimerGroup;
use static_cell::StaticCell;

use crate::shared::SharedCore;

esp_bootloader_esp_idf::esp_app_desc!();

static CORE: StaticCell<SharedCore> = StaticCell::new();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    esp_println::logger::init_logger_from_env();
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    heap::init();
    log::info!("olivaw-drone {} on {BOARD_NAME}", env!("CARGO_PKG_VERSION"));
    log::info!("PROPELLERS OFF unless this is a tethered or thrust test. Motors stay off until armed.");

    let board = match Board::init(peripherals) {
        Ok(b) => b,
        Err(e) => {
            log::error!("board init failed: {e}");
            halt().await
        }
    };
    let timg0 = TimerGroup::new(board.radio.timg0);
    esp_rtos::start(timg0.timer0, board.radio.sw_int0);

    // What answers on the bus: the first thing to look at when the IMU is not found.
    let found = drone_board::i2c::scan(board.i2c, |addr| log::info!("i2c: device at {addr:#04x}")).await;
    log::info!(
        "i2c: {found} device(s) on SDA {} / SCL {}",
        drone_params::I2C_SDA_GPIO,
        drone_params::I2C_SCL_GPIO
    );

    // The IMU: probe, then configure exactly as the simulator assumes (params.toml).
    let imu = match Mpu6x::probe(drone_board::i2c::device(board.i2c), drone_params::IMU_I2C_ADDR).await {
        Ok(mut dev) => match dev.init(ImuConfig::DRONE, &mut embassy_time::Delay).await {
            Ok(()) => {
                log::info!(
                    "imu: {} at {:#04x}",
                    dev.chip().name(),
                    drone_params::IMU_I2C_ADDR
                );
                Some(dev)
            }
            Err(e) => {
                log::error!("imu: init failed {e:?}");
                None
            }
        },
        Err(e) => {
            log::error!("imu: not found ({e:?}): the drone will not arm (docs/08-troubleshooting.md)");
            None
        }
    };

    let mac = esp_hal::efuse::base_mac_address();
    let mac_suffix = match mac.as_bytes() {
        [.., a, b] => [*a, *b],
        _ => [0; 2],
    };
    let ssid = net::ap_ssid(mac_suffix);
    let rng = Rng::new();
    let seed = (u64::from(rng.random()) << 32) | u64::from(rng.random());
    let net = net::init(board.radio.wifi, seed, &ssid)
        .map_err(|e| log::error!("wifi: radio init failed ({e:?}): no link, the drone cannot arm"))
        .ok();

    let core: &'static SharedCore = CORE.init_with(|| Mutex::new(RefCell::new(Core::new())));
    spawn(
        spawner,
        "control",
        tasks::control::run(core, board.motors, imu, board.battery, board.watchdog),
    );
    spawn(spawner, "led", tasks::led::run(core, board.leds));
    if let Some(net) = net {
        let [a, b, c, d] = drone_params::AP_IP;
        log::info!(
            "wifi: access point '{ssid}' (password '{}'), drone at {a}.{b}.{c}.{d}:{}",
            drone_params::AP_PASSWORD,
            drone_params::UDP_PORT
        );
        spawn(spawner, "net_stack", tasks::net_stack::run(net.runner));
        spawn(spawner, "dhcp_server", tasks::dhcp_server::run(net.stack));
        spawn(spawner, "link", tasks::link::run(core, net.stack, net.controller));
    }

    loop {
        Timer::after(Duration::from_secs(60)).await;
        let (free, used) = heap::stats();
        log::info!("heap: {used} used / {free} free");
    }
}

/// Spawn a task or say which one could not start.
fn spawn<S>(spawner: Spawner, name: &str, token: Result<SpawnToken<S>, SpawnError>) {
    match token {
        Ok(token) => spawner.spawn(token),
        Err(e) => log::error!("could not spawn task {name}: {e:?}"),
    }
}

/// Park forever after an unrecoverable init error. No motor pin was ever driven.
async fn halt() -> ! {
    loop {
        Timer::after(Duration::from_secs(60)).await;
    }
}
