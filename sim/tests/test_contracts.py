"""What the simulator and the firmware must agree on."""

import json

import pytest

from drone_sim import FIXTURES, codegen, fixtures, proto
from drone_sim.params import load


def test_generated_constants_are_current():
    assert codegen.OUT.read_text() == codegen.render(load()), "run `uv run drone codegen`"


def test_fixtures_are_current():
    for name, text in fixtures.render().items():
        assert (FIXTURES / name).read_text() == text, f"run `uv run drone fixtures` ({name})"


def test_crc_check_value():
    assert proto.crc16(b"123456789") == 0x29B1


def test_frames_round_trip():
    entries = {e["name"]: e for e in json.loads((FIXTURES / "proto.json").read_text())}
    seq, tel = proto.decode_reply(bytes.fromhex(entries["telemetry"]["hex"]))
    assert seq == 500 and isinstance(tel, proto.Telemetry)
    assert (tel.state, tel.vbat_mv, tel.rpy_cdeg) == ("armed", 3870, (1234, -567, 9000))
    seq, ack = proto.decode_reply(bytes.fromhex(entries["ack"]["hex"]))
    assert (seq, ack) == (3, proto.Ack(proto.T_ARM, 7, "not_level"))
    assert len(bytes.fromhex(entries["telemetry"]["hex"])) == 39 <= 48


def test_damaged_frames_are_rejected():
    good = proto.ack(1, proto.Ack(proto.T_PING, 1, "ok"))
    with pytest.raises(ValueError):
        proto.decode_reply(good[:-1] + bytes([good[-1] ^ 1]))
    with pytest.raises(ValueError):
        proto.decode_reply(b"\x00" + good[1:])
    with pytest.raises(ValueError):
        proto.decode_reply(proto.ping(1))          # a command is not a reply


def test_safety_numbers_are_sane():
    s, c = load()["safety"], load()["control"]
    assert s["link_timeout_ms"] >= 5 * 1000 / c["telemetry_hz"], "the timeout must survive a few lost setpoints"
    assert s["tilt_limit_deg"] > c["max_angle_deg"] + 20
    assert s["rig_throttle_cap_permille"] < 1000 * load().hover_fraction, "on the rig the drone must not be able to lift itself"
    assert load()["rig"]["stop_angle_deg"] < s["tilt_limit_deg"]
