//! Frame types, encoding and decoding.

use crate::crc::crc16;

/// First byte of every frame.
pub const MAGIC: u8 = 0xD7;
/// Longest frame (telemetry).
pub const MAX_FRAME: usize = 48;
/// The arm command carries this, so a stray frame cannot arm.
pub const ARM_KEY: u16 = 0xA55A;

const T_SETPOINT: u8 = 0x01;
const T_ARM: u8 = 0x02;
const T_STOP: u8 = 0x03;
const T_MOTOR_TEST: u8 = 0x04;
const T_THROTTLE_CAP: u8 = 0x05;
const T_PING: u8 = 0x06;
const T_TELEMETRY: u8 = 0x81;
const T_ACK: u8 = 0x82;

/// Ground station to drone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// The pilot's sticks, sent at 50 Hz. This is also the link heartbeat.
    Setpoint {
        /// Collective thrust, thousandths of full.
        throttle_permille: u16,
        /// Roll angle, hundredths of a degree, left side up positive.
        roll_cdeg: i16,
        /// Pitch angle, hundredths of a degree, nose down positive.
        pitch_cdeg: i16,
        /// Yaw rate, tenths of a degree per second, counter-clockwise positive.
        yaw_rate_ddps: i16,
    },
    /// Arm (the key is checked while decoding).
    Arm,
    /// Motors off, now, from any state.
    Stop,
    /// Spin the motors in `mask` (bit 0 = M1) at a fixed duty for a short time. Disarmed only.
    MotorTest {
        /// Which motors: bit 0 = M1 ... bit 3 = M4.
        mask: u8,
        /// Duty, thousandths.
        duty_permille: u16,
        /// How long, milliseconds.
        duration_ms: u16,
    },
    /// Limit the throttle (tethered tests).
    ThrottleCap {
        /// Largest throttle accepted, thousandths.
        permille: u16,
    },
    /// Ask for an acknowledgement.
    Ping,
}

/// Why a frame was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Shorter than a header and a checksum, or the wrong length for its type.
    Length,
    /// The first byte is not the magic.
    Magic,
    /// The checksum does not match.
    Crc,
    /// Unknown frame type.
    Type,
    /// An arm frame without the right key.
    Key,
}

/// The flight controller's state, as sent in telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    /// Waiting for the gyro to be still.
    Calibrating = 0,
    /// Motors off.
    Disarmed = 1,
    /// Flying.
    Armed = 2,
    /// Level, thrust ramping to zero.
    Failsafe = 3,
    /// A motor test is running.
    MotorTest = 4,
}

/// Why the drone last left the armed state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reason {
    /// It has not been armed since boot.
    Boot = 0,
    /// A stop command.
    Command = 1,
    /// No setpoint for too long.
    LinkLoss = 2,
    /// Tilted past the limit.
    Tilt = 3,
    /// The IMU stopped answering.
    ImuFault = 4,
    /// The battery reached the critical voltage.
    Battery = 5,
}

/// Answer to a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AckCode {
    /// Done.
    Ok = 0,
    /// Refused: the gyro calibration has not finished.
    Calibrating = 1,
    /// Refused: the throttle is not low.
    ThrottleHigh = 2,
    /// Refused: not level.
    NotLevel = 3,
    /// Refused: moving.
    Moving = 4,
    /// Refused: the IMU is not answering.
    ImuFault = 5,
    /// Refused: battery low.
    BatteryLow = 6,
    /// Refused: no setpoint is arriving.
    NoSetpoint = 7,
    /// Refused: not possible in the current state.
    Busy = 8,
    /// Refused: a value is out of range.
    BadValue = 9,
}

/// An acknowledgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ack {
    /// Type byte of the command answered.
    pub command_type: u8,
    /// Its sequence number.
    pub command_seq: u16,
    /// The verdict.
    pub code: AckCode,
}

/// Drone to ground station, 50 Hz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Telemetry {
    /// Milliseconds since boot.
    pub ms: u32,
    /// State.
    pub state: State,
    /// Why it last disarmed.
    pub reason: Reason,
    /// Bit 0: mixer saturated. Bit 1: link alive. Bit 2: IMU healthy. Bit 3: battery low.
    pub flags: u8,
    /// Roll, pitch, yaw, hundredths of a degree.
    pub rpy_cdeg: [i16; 3],
    /// Body rates, tenths of a degree per second.
    pub gyro_ddps: [i16; 3],
    /// Motor duty, thousandths, M1 to M4.
    pub duty_permille: [u16; 4],
    /// Battery, millivolt (0 = not measured).
    pub vbat_mv: u16,
    /// The throttle cap in force.
    pub throttle_cap_permille: u16,
    /// How long the last control tick took, microseconds.
    pub loop_us: u16,
}

/// Anything the drone sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// A telemetry frame.
    Telemetry(Telemetry),
    /// An acknowledgement.
    Ack(Ack),
}

struct Writer<'a> {
    buf: &'a mut [u8],
    n: usize,
}

impl Writer<'_> {
    fn u8(&mut self, v: u8) {
        if let Some(slot) = self.buf.get_mut(self.n) {
            *slot = v;
        }
        self.n += 1;
    }
    fn u16(&mut self, v: u16) {
        for b in v.to_le_bytes() {
            self.u8(b);
        }
    }
    fn i16(&mut self, v: i16) {
        self.u16(v as u16);
    }
    /// Append the checksum; the frame length, or 0 if `buf` was too short.
    fn finish(mut self) -> usize {
        if self.n + 2 > self.buf.len() {
            return 0;
        }
        let crc = crc16(&self.buf[..self.n]);
        self.u16(crc);
        self.n
    }
}

fn start(buf: &mut [u8], frame_type: u8, seq: u16) -> Writer<'_> {
    let mut w = Writer { buf, n: 0 };
    w.u8(MAGIC);
    w.u8(frame_type);
    w.u16(seq);
    w
}

/// Write a command frame into `buf`. Returns its length, or 0 if `buf` is too short.
pub fn encode_command(seq: u16, command: &Command, buf: &mut [u8]) -> usize {
    match *command {
        Command::Setpoint {
            throttle_permille,
            roll_cdeg,
            pitch_cdeg,
            yaw_rate_ddps,
        } => {
            let mut w = start(buf, T_SETPOINT, seq);
            w.u16(throttle_permille);
            w.i16(roll_cdeg);
            w.i16(pitch_cdeg);
            w.i16(yaw_rate_ddps);
            w.finish()
        }
        Command::Arm => {
            let mut w = start(buf, T_ARM, seq);
            w.u16(ARM_KEY);
            w.finish()
        }
        Command::Stop => start(buf, T_STOP, seq).finish(),
        Command::MotorTest {
            mask,
            duty_permille,
            duration_ms,
        } => {
            let mut w = start(buf, T_MOTOR_TEST, seq);
            w.u8(mask);
            w.u16(duty_permille);
            w.u16(duration_ms);
            w.finish()
        }
        Command::ThrottleCap { permille } => {
            let mut w = start(buf, T_THROTTLE_CAP, seq);
            w.u16(permille);
            w.finish()
        }
        Command::Ping => start(buf, T_PING, seq).finish(),
    }
}

/// Write a telemetry frame. Returns its length, or 0 if `buf` is too short.
pub fn encode_telemetry(seq: u16, t: &Telemetry, buf: &mut [u8]) -> usize {
    let mut w = start(buf, T_TELEMETRY, seq);
    w.u16(t.ms as u16);
    w.u16((t.ms >> 16) as u16);
    w.u8(t.state as u8);
    w.u8(t.reason as u8);
    w.u8(t.flags);
    for v in t.rpy_cdeg.iter().chain(&t.gyro_ddps) {
        w.i16(*v);
    }
    for v in t.duty_permille {
        w.u16(v);
    }
    w.u16(t.vbat_mv);
    w.u16(t.throttle_cap_permille);
    w.u16(t.loop_us);
    w.finish()
}

/// Write an acknowledgement. Returns its length, or 0 if `buf` is too short.
pub fn encode_ack(seq: u16, ack: &Ack, buf: &mut [u8]) -> usize {
    let mut w = start(buf, T_ACK, seq);
    w.u8(ack.command_type);
    w.u16(ack.command_seq);
    w.u8(ack.code as u8);
    w.finish()
}

fn u16_at(p: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([p[i], p[i + 1]])
}

fn i16_at(p: &[u8], i: usize) -> i16 {
    u16_at(p, i) as i16
}

/// Header and checksum: `(type, seq, payload)`.
fn open(frame: &[u8]) -> Result<(u8, u16, &[u8]), DecodeError> {
    if frame.len() < 6 || frame.len() > MAX_FRAME {
        return Err(DecodeError::Length);
    }
    if frame[0] != MAGIC {
        return Err(DecodeError::Magic);
    }
    let body = frame.len() - 2;
    if crc16(&frame[..body]) != u16_at(frame, body) {
        return Err(DecodeError::Crc);
    }
    Ok((frame[1], u16_at(frame, 2), &frame[4..body]))
}

/// Parse a frame from the ground station: `(sequence number, type byte, command)`.
///
/// # Errors
///
/// A [`DecodeError`] if the frame is damaged, unknown or the wrong length.
pub fn decode_command(frame: &[u8]) -> Result<(u16, u8, Command), DecodeError> {
    let (t, seq, p) = open(frame)?;
    let need = |n: usize| {
        if p.len() == n {
            Ok(())
        } else {
            Err(DecodeError::Length)
        }
    };
    let command = match t {
        T_SETPOINT => {
            need(8)?;
            Command::Setpoint {
                throttle_permille: u16_at(p, 0),
                roll_cdeg: i16_at(p, 2),
                pitch_cdeg: i16_at(p, 4),
                yaw_rate_ddps: i16_at(p, 6),
            }
        }
        T_ARM => {
            need(2)?;
            if u16_at(p, 0) != ARM_KEY {
                return Err(DecodeError::Key);
            }
            Command::Arm
        }
        T_STOP => {
            need(0)?;
            Command::Stop
        }
        T_MOTOR_TEST => {
            need(5)?;
            Command::MotorTest {
                mask: p[0],
                duty_permille: u16_at(p, 1),
                duration_ms: u16_at(p, 3),
            }
        }
        T_THROTTLE_CAP => {
            need(2)?;
            Command::ThrottleCap {
                permille: u16_at(p, 0),
            }
        }
        T_PING => {
            need(0)?;
            Command::Ping
        }
        _ => return Err(DecodeError::Type),
    };
    Ok((seq, t, command))
}

fn state_from(v: u8) -> Option<State> {
    [
        State::Calibrating,
        State::Disarmed,
        State::Armed,
        State::Failsafe,
        State::MotorTest,
    ]
    .into_iter()
    .find(|s| *s as u8 == v)
}

fn reason_from(v: u8) -> Option<Reason> {
    [
        Reason::Boot,
        Reason::Command,
        Reason::LinkLoss,
        Reason::Tilt,
        Reason::ImuFault,
        Reason::Battery,
    ]
    .into_iter()
    .find(|r| *r as u8 == v)
}

fn code_from(v: u8) -> Option<AckCode> {
    use AckCode::{
        BadValue, BatteryLow, Busy, Calibrating, ImuFault, Moving, NoSetpoint, NotLevel, Ok, ThrottleHigh,
    };
    [
        Ok,
        Calibrating,
        ThrottleHigh,
        NotLevel,
        Moving,
        ImuFault,
        BatteryLow,
        NoSetpoint,
        Busy,
        BadValue,
    ]
    .into_iter()
    .find(|c| *c as u8 == v)
}

/// Parse a frame from the drone: `(sequence number, reply)`. Used by tests and host tools.
///
/// # Errors
///
/// A [`DecodeError`] if the frame is damaged, unknown or the wrong length.
pub fn decode_reply(frame: &[u8]) -> Result<(u16, Reply), DecodeError> {
    let (t, seq, p) = open(frame)?;
    match t {
        T_TELEMETRY if p.len() == 33 => {
            let state = state_from(p[4]).ok_or(DecodeError::Type)?;
            let reason = reason_from(p[5]).ok_or(DecodeError::Type)?;
            Ok((
                seq,
                Reply::Telemetry(Telemetry {
                    ms: u32::from(u16_at(p, 0)) | (u32::from(u16_at(p, 2)) << 16),
                    state,
                    reason,
                    flags: p[6],
                    rpy_cdeg: [i16_at(p, 7), i16_at(p, 9), i16_at(p, 11)],
                    gyro_ddps: [i16_at(p, 13), i16_at(p, 15), i16_at(p, 17)],
                    duty_permille: [u16_at(p, 19), u16_at(p, 21), u16_at(p, 23), u16_at(p, 25)],
                    vbat_mv: u16_at(p, 27),
                    throttle_cap_permille: u16_at(p, 29),
                    loop_us: u16_at(p, 31),
                }),
            ))
        }
        T_ACK if p.len() == 4 => {
            let code = code_from(p[3]).ok_or(DecodeError::Type)?;
            Ok((
                seq,
                Reply::Ack(Ack {
                    command_type: p[0],
                    command_seq: u16_at(p, 1),
                    code,
                }),
            ))
        }
        T_TELEMETRY | T_ACK => Err(DecodeError::Length),
        _ => Err(DecodeError::Type),
    }
}
