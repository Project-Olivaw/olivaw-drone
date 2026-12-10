"""The wire protocol, Python side (docs/protocol.md). Mirrors firmware/drone-proto; both are tested
against fixtures/proto.json, which `drone fixtures` writes from this file."""

from __future__ import annotations

import struct
from dataclasses import asdict, dataclass

MAGIC = 0xD7
ARM_KEY = 0xA55A
T_SETPOINT, T_ARM, T_STOP, T_MOTOR_TEST, T_THROTTLE_CAP, T_PING = 0x01, 0x02, 0x03, 0x04, 0x05, 0x06
T_TELEMETRY, T_ACK = 0x81, 0x82
STATES = ["calibrating", "disarmed", "armed", "failsafe", "motor_test"]
REASONS = ["boot", "command", "link_loss", "tilt", "imu_fault", "battery"]
ACK_CODES = ["ok", "calibrating", "throttle_high", "not_level", "moving", "imu_fault", "battery_low", "no_setpoint",
             "busy", "bad_value"]
FLAG_SATURATED, FLAG_LINK, FLAG_IMU, FLAG_BATTERY_LOW = 1, 2, 4, 8
_TELEMETRY = struct.Struct("<IBBB3h3h4HHHH")


def crc16(data: bytes) -> int:
    """CRC-16/CCITT-FALSE."""
    crc = 0xFFFF
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x1021 if crc & 0x8000 else crc << 1) & 0xFFFF
    return crc


def frame(frame_type: int, seq: int, payload: bytes = b"") -> bytes:
    body = struct.pack("<BBH", MAGIC, frame_type, seq & 0xFFFF) + payload
    return body + struct.pack("<H", crc16(body))


def setpoint(seq: int, throttle_permille: int, roll_cdeg: int = 0, pitch_cdeg: int = 0, yaw_rate_ddps: int = 0) -> bytes:
    return frame(T_SETPOINT, seq, struct.pack("<Hhhh", throttle_permille, roll_cdeg, pitch_cdeg, yaw_rate_ddps))


def arm(seq: int) -> bytes:
    return frame(T_ARM, seq, struct.pack("<H", ARM_KEY))


def stop(seq: int) -> bytes:
    return frame(T_STOP, seq)


def motor_test(seq: int, mask: int, duty_permille: int, duration_ms: int) -> bytes:
    return frame(T_MOTOR_TEST, seq, struct.pack("<BHH", mask, duty_permille, duration_ms))


def throttle_cap(seq: int, permille: int) -> bytes:
    return frame(T_THROTTLE_CAP, seq, struct.pack("<H", permille))


def ping(seq: int) -> bytes:
    return frame(T_PING, seq)


@dataclass(frozen=True)
class Telemetry:
    ms: int
    state: str
    reason: str
    flags: int
    rpy_cdeg: tuple[int, int, int]
    gyro_ddps: tuple[int, int, int]
    duty_permille: tuple[int, int, int, int]
    vbat_mv: int
    throttle_cap_permille: int
    loop_us: int


@dataclass(frozen=True)
class Ack:
    command_type: int
    command_seq: int
    code: str


def telemetry(seq: int, t: Telemetry) -> bytes:
    payload = _TELEMETRY.pack(t.ms, STATES.index(t.state), REASONS.index(t.reason), t.flags, *t.rpy_cdeg, *t.gyro_ddps,
                              *t.duty_permille, t.vbat_mv, t.throttle_cap_permille, t.loop_us)
    return frame(T_TELEMETRY, seq, payload)


def ack(seq: int, a: Ack) -> bytes:
    return frame(T_ACK, seq, struct.pack("<BHB", a.command_type, a.command_seq, ACK_CODES.index(a.code)))


def decode_reply(data: bytes) -> tuple[int, Telemetry | Ack]:
    """Parse a frame from the drone. Raises ValueError on anything damaged."""
    if len(data) < 6 or data[0] != MAGIC:
        raise ValueError("not a frame")
    if crc16(data[:-2]) != struct.unpack("<H", data[-2:])[0]:
        raise ValueError("bad checksum")
    frame_type, seq = data[1], struct.unpack("<H", data[2:4])[0]
    payload = data[4:-2]
    if frame_type == T_TELEMETRY and len(payload) == _TELEMETRY.size:
        v = _TELEMETRY.unpack(payload)
        return seq, Telemetry(v[0], STATES[v[1]], REASONS[v[2]], v[3], tuple(v[4:7]), tuple(v[7:10]), tuple(v[10:14]),
                              v[14], v[15], v[16])
    if frame_type == T_ACK and len(payload) == 4:
        t, s, c = struct.unpack("<BHB", payload)
        return seq, Ack(t, s, ACK_CODES[c])
    raise ValueError(f"unknown frame type 0x{frame_type:02x} or wrong length")


def fixture() -> list[dict]:
    """Golden frames: name, bytes as hex, and the fields."""
    tel = Telemetry(123456, "armed", "boot", FLAG_LINK | FLAG_IMU, (1234, -567, 9000), (-15, 20, 3000),
                    (690, 700, 680, 710), 3870, 300, 412)
    a = Ack(T_ARM, 7, "not_level")
    return [
        {"name": "setpoint", "hex": setpoint(1, 420, -1500, 250, -900).hex(),
         "fields": {"seq": 1, "throttle_permille": 420, "roll_cdeg": -1500, "pitch_cdeg": 250, "yaw_rate_ddps": -900}},
        {"name": "arm", "hex": arm(7).hex(), "fields": {"seq": 7}},
        {"name": "stop", "hex": stop(65535).hex(), "fields": {"seq": 65535}},
        {"name": "motor_test", "hex": motor_test(9, 0b0100, 150, 1000).hex(),
         "fields": {"seq": 9, "mask": 4, "duty_permille": 150, "duration_ms": 1000}},
        {"name": "throttle_cap", "hex": throttle_cap(10, 300).hex(), "fields": {"seq": 10, "permille": 300}},
        {"name": "ping", "hex": ping(11).hex(), "fields": {"seq": 11}},
        {"name": "telemetry", "hex": telemetry(500, tel).hex(), "fields": {"seq": 500, **asdict(tel)}},
        {"name": "ack", "hex": ack(3, a).hex(), "fields": {"seq": 3, **asdict(a)}},
    ]
