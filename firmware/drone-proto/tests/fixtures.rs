//! The frames in `fixtures/proto.json` (written by the simulator) decode to the same fields here,
//! and encoding those fields gives the same bytes.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used, clippy::expect_used)]

use drone_proto::{
    Ack, AckCode, Command, DecodeError, Reason, Reply, State, Telemetry, decode_command, decode_reply,
    encode_ack, encode_command, encode_telemetry,
};
use serde_json::Value;

fn fixture() -> Vec<Value> {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/proto.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn entry(name: &str) -> (Vec<u8>, Value) {
    let all = fixture();
    let e = all
        .iter()
        .find(|e| e["name"] == name)
        .unwrap_or_else(|| panic!("no fixture {name}"));
    (unhex(e["hex"].as_str().unwrap()), e["fields"].clone())
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap()
}

fn check_command(name: &str, expected: Command) {
    let (bytes, fields) = entry(name);
    let (seq, _, command) = decode_command(&bytes).unwrap();
    assert_eq!(command, expected, "{name}");
    assert_eq!(i64::from(seq), int(&fields["seq"]), "{name}");
    let mut buf = [0u8; 48];
    let n = encode_command(seq, &command, &mut buf);
    assert_eq!(&buf[..n], &bytes[..], "{name}: encoding differs from the fixture");
}

#[test]
fn commands_match_the_fixture() {
    let (_, f) = entry("setpoint");
    check_command(
        "setpoint",
        Command::Setpoint {
            throttle_permille: int(&f["throttle_permille"]) as u16,
            roll_cdeg: int(&f["roll_cdeg"]) as i16,
            pitch_cdeg: int(&f["pitch_cdeg"]) as i16,
            yaw_rate_ddps: int(&f["yaw_rate_ddps"]) as i16,
        },
    );
    check_command("arm", Command::Arm);
    check_command("stop", Command::Stop);
    let (_, f) = entry("motor_test");
    check_command(
        "motor_test",
        Command::MotorTest {
            mask: int(&f["mask"]) as u8,
            duty_permille: int(&f["duty_permille"]) as u16,
            duration_ms: int(&f["duration_ms"]) as u16,
        },
    );
    let (_, f) = entry("throttle_cap");
    check_command(
        "throttle_cap",
        Command::ThrottleCap {
            permille: int(&f["permille"]) as u16,
        },
    );
    check_command("ping", Command::Ping);
}

#[test]
fn telemetry_matches_the_fixture() {
    let (bytes, f) = entry("telemetry");
    let three = |k: &str| [int(&f[k][0]) as i16, int(&f[k][1]) as i16, int(&f[k][2]) as i16];
    let expected = Telemetry {
        ms: int(&f["ms"]) as u32,
        state: State::Armed,
        reason: Reason::Boot,
        flags: int(&f["flags"]) as u8,
        rpy_cdeg: three("rpy_cdeg"),
        gyro_ddps: three("gyro_ddps"),
        duty_permille: [0, 1, 2, 3].map(|i| int(&f["duty_permille"][i]) as u16),
        vbat_mv: int(&f["vbat_mv"]) as u16,
        throttle_cap_permille: int(&f["throttle_cap_permille"]) as u16,
        loop_us: int(&f["loop_us"]) as u16,
    };
    assert_eq!(f["state"], "armed");
    assert_eq!(decode_reply(&bytes).unwrap(), (500, Reply::Telemetry(expected)));
    let mut buf = [0u8; 48];
    let n = encode_telemetry(500, &expected, &mut buf);
    assert_eq!(&buf[..n], &bytes[..]);
}

#[test]
fn ack_matches_the_fixture() {
    let (bytes, f) = entry("ack");
    let expected = Ack {
        command_type: int(&f["command_type"]) as u8,
        command_seq: 7,
        code: AckCode::NotLevel,
    };
    assert_eq!(f["code"], "not_level");
    assert_eq!(decode_reply(&bytes).unwrap(), (3, Reply::Ack(expected)));
    let mut buf = [0u8; 48];
    let n = encode_ack(3, &expected, &mut buf);
    assert_eq!(&buf[..n], &bytes[..]);
}

#[test]
fn damaged_frames_are_rejected() {
    let (bytes, _) = entry("arm");
    let mut flipped = bytes.clone();
    flipped[4] ^= 0x01;
    assert_eq!(decode_command(&flipped), Err(DecodeError::Crc));
    assert_eq!(decode_command(&bytes[..5]), Err(DecodeError::Length));
    let mut magic = bytes.clone();
    magic[0] = 0x00;
    assert_eq!(decode_command(&magic), Err(DecodeError::Magic));
    // an arm frame with a valid checksum but the wrong key
    let mut wrong_key = [0u8; 8];
    wrong_key[..4].copy_from_slice(&bytes[..4]);
    let crc = drone_proto::crc16(&wrong_key[..6]);
    wrong_key[6..].copy_from_slice(&crc.to_le_bytes());
    assert_eq!(decode_command(&wrong_key), Err(DecodeError::Key));
    // a telemetry frame is not a command, and a short buffer encodes nothing
    let (telemetry, _) = entry("telemetry");
    assert_eq!(decode_command(&telemetry), Err(DecodeError::Type));
    assert_eq!(encode_command(1, &Command::Ping, &mut [0u8; 5]), 0);
}
