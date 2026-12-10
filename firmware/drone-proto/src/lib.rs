//! The wire protocol between the ground station and the drone: small binary frames in UDP
//! datagrams, one frame per datagram. `docs/protocol.md` is the reference; `fixtures/proto.json`
//! pins the bytes, written by `sim/src/drone_sim/proto.py` and asserted here.
//!
//! ```text
//! [0]    magic 0xD7
//! [1]    frame type
//! [2..4] sequence number, u16 little-endian
//! [4..]  payload, little-endian
//! last 2 CRC-16/CCITT-FALSE of everything before, little-endian
//! ```
#![no_std]

mod crc;
mod frames;

pub use crc::crc16;
pub use frames::{
    ARM_KEY, Ack, AckCode, Command, DecodeError, MAGIC, MAX_FRAME, Reason, Reply, State, Telemetry,
    decode_command, decode_reply, encode_ack, encode_command, encode_telemetry,
};
