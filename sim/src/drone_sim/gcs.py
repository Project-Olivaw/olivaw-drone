"""A small ground station for the bench: talks to the real drone over its Wi-Fi access point.

It never flies the drone free. It can watch telemetry, spin one motor with the propellers off,
and run the tethered rig with a capped throttle. Ctrl-C always sends a stop.
An independent way to cut the power must be within reach every time: docs/07-safety.md.
"""

from __future__ import annotations

import socket
import time

from drone_sim import proto
from drone_sim.params import load


class Link:
    def __init__(self, host: str | None = None, port: int | None = None) -> None:
        link = load()["link"]
        self.addr = (host or ".".join(str(v) for v in link["ap_ip"]), port or link["udp_port"])
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.settimeout(0.02)
        self.seq = 0

    def send(self, make, *args: int) -> None:
        self.seq = (self.seq + 1) & 0xFFFF
        self.sock.sendto(make(self.seq, *args), self.addr)

    def poll(self) -> list[proto.Telemetry | proto.Ack]:
        """Everything that arrived, damaged frames dropped."""
        out = []
        while True:
            try:
                data, _ = self.sock.recvfrom(256)
                out.append(proto.decode_reply(data)[1])
            except TimeoutError:
                return out
            except ValueError:
                continue

    def stop(self) -> None:
        for _ in range(5):                       # UDP may lose one; a stop is worth repeating
            self.send(proto.stop)
            time.sleep(0.01)


def show(t: proto.Telemetry) -> str:
    r, p, y = (v / 100 for v in t.rpy_cdeg)
    flags = "".join(c if t.flags & bit else "-" for c, bit in (("S", 1), ("L", 2), ("I", 4), ("B", 8)))
    return (f"{t.ms / 1000:8.2f}s {t.state:<11} {t.reason:<9} {flags} rpy {r:+6.1f} {p:+6.1f} {y:+6.1f} deg  "
            f"duty {t.duty_permille}  {t.vbat_mv} mV  cap {t.throttle_cap_permille}  loop {t.loop_us} us")


def monitor(link: Link, seconds: float) -> None:
    """Print telemetry. Pings keep the drone answering; no setpoint is sent, so it cannot arm."""
    end = time.monotonic() + seconds
    try:
        while time.monotonic() < end:
            link.send(proto.ping)
            for m in link.poll():
                print(show(m) if isinstance(m, proto.Telemetry) else f"ack {m.code}")
            time.sleep(0.2)
    except KeyboardInterrupt:
        pass


def motor_test(link: Link, motor: int, permille: int, ms: int) -> None:
    """Spin motor 1 to 4 (0: all four) at a fixed duty. PROPELLERS OFF unless this is the thrust stand."""
    mask = 0b1111 if motor == 0 else 1 << (motor - 1)
    try:
        link.send(proto.motor_test, mask, permille, ms)
        end = time.monotonic() + ms / 1000 + 0.3
        while time.monotonic() < end:
            for m in link.poll():
                print(show(m) if isinstance(m, proto.Telemetry) else f"ack {m.code}")
    finally:
        link.stop()


def rig(link: Link, cap_permille: int, roll_deg: float, seconds: float, step_deg: float) -> None:
    """Tethered run: arm, hold `roll_deg` at the capped throttle, optionally step, stop."""
    try:
        for _ in range(10):                      # setpoints first: arming needs a live link
            link.send(proto.setpoint, 0, 0, 0, 0)
            time.sleep(0.02)
        link.send(proto.throttle_cap, cap_permille)
        link.send(proto.arm)
        time.sleep(0.05)
        acks = [m.code for m in link.poll() if isinstance(m, proto.Ack)]
        print("acks:", acks)
        if not acks or acks[-1] != "ok":
            print("not armed; nothing spins")
            return
        t0 = time.monotonic()
        while (now := time.monotonic() - t0) < seconds:
            roll = roll_deg + (step_deg if now > seconds / 2 else 0.0)
            link.send(proto.setpoint, 1000, round(roll * 100), 0, 0)
            for m in link.poll():
                if isinstance(m, proto.Telemetry):
                    print(show(m))
            time.sleep(0.02)
    except KeyboardInterrupt:
        print("stop")
    finally:
        link.stop()
