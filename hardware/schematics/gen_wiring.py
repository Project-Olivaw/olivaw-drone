"""Draw the drone's wiring pictures (SVG + PNG) from hardware/params.toml.

    cd sim && uv run python ../hardware/schematics/gen_wiring.py

01-motor-layout: the board from above: which motor is which, which way it turns, which GPIO.
02-wiring: what is connected to what on the board, and the switch lead you add to the battery.
03-switch-lead: how to make that lead from two PH 2.0 connector sets and a switch.
The board is bought assembled: nothing here is soldered by you except the four motors and the
switch lead. Every GPIO number is Espressif's and is [measure] on a clone until docs/05 is done.
"""

from __future__ import annotations

import math
import tomllib
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Circle, FancyArrowPatch, FancyBboxPatch, Polygon, Rectangle

HERE = Path(__file__).resolve().parent
P = tomllib.loads((HERE.parent / "params.toml").read_text())
PINS, FRAME = P["pins"], P["frame"]
C = {"board": "#1d3557", "ccw": "#d95f02", "cw": "#1b7f6b", "power": "#d62828", "gnd": "#222222", "sig": "#ff8c00",
     "i2c": "#2a6f97", "led": "#6a4c93", "text": "#111111", "muted": "#6c757d", "fill": "#f1f3f5"}


def save(fig, name: str) -> None:
    for ext in ("svg", "png"):
        fig.savefig(HERE / f"{name}.{ext}", dpi=150, bbox_inches="tight", facecolor="white")
    plt.close(fig)
    print(f"wrote {HERE / name}.svg and .png")


def spin_arrow(ax, x: float, y: float, r: float, ccw: bool, color: str) -> None:
    a0, a1 = (30, 300) if ccw else (150, -120)
    t = [math.radians(a0 + (a1 - a0) * k / 40) for k in range(41)]
    ax.plot([x + r * math.cos(a) for a in t], [y + r * math.sin(a) for a in t], color=color, lw=2.2)
    end, before = t[-1], t[-3]
    ax.add_patch(FancyArrowPatch((x + r * math.cos(before), y + r * math.sin(before)), (x + r * math.cos(end), y + r * math.sin(end)),
                                 arrowstyle="-|>", mutation_scale=16, color=color, lw=2.2))


def motor_layout() -> None:
    """Seen from above, nose up the page. Body axes: x forward, y left."""
    half, prop_r = FRAME["motor_square_mm"] / 2, P["props"]["diameter_mm"] / 2
    core = FRAME["core_size_mm"] / 2
    fig, ax = plt.subplots(figsize=(8.2, 8.6))
    ax.add_patch(Rectangle((-core, -core), 2 * core, 2 * core, facecolor=C["board"], edgecolor="none"))
    for m in P["motor"]:
        sx, sy = m["sign_xy"]
        px, py = -sy * half, sx * half                      # page x = -body y (left is left), page y = body x
        ax.plot([-sy * core * 0.9, px], [sx * core * 0.9, py], color=C["board"], lw=9, solid_capstyle="round")
    ax.text(0, 4, "ESP32-S3\nboard", color="white", ha="center", va="center", fontsize=11, weight="bold")
    ax.add_patch(Rectangle((-9, -core - 13), 18, 13, facecolor=C["board"], edgecolor="none"))
    ax.text(0, -core - 17, "antenna: the BACK", ha="center", va="top", fontsize=10, color=C["text"])
    ax.add_patch(Polygon([(-6, core + 8), (6, core + 8), (0, core + 20)], closed=True, facecolor=C["power"], edgecolor="none"))
    ax.text(0, core + 23, "FRONT (+x)", ha="center", va="bottom", fontsize=11, weight="bold", color=C["power"])
    for i, m in enumerate(P["motor"]):
        sx, sy = m["sign_xy"]
        px, py = -sy * half, sx * half
        ccw = m["spin"] > 0
        color = C["ccw"] if ccw else C["cw"]
        ax.add_patch(Circle((px, py), prop_r, facecolor=color, alpha=0.13, edgecolor=color, lw=1.5))
        ax.add_patch(Circle((px, py), 3.5, facecolor=C["gnd"], edgecolor="none"))
        spin_arrow(ax, px, py, prop_r * 0.62, ccw, color)
        gpio = PINS[f"motor_m{i + 1}_gpio"]
        label = (f"{m['name']}  {m['position']}\nGPIO {gpio}\n"
                 f"{'counter-clockwise' if ccw else 'clockwise'}\npropeller {'B' if ccw else 'A'}")
        ax.text(px, py + (prop_r + 4) * (1 if sx > 0 else -1), label, ha="center", va="bottom" if sx > 0 else "top",
                fontsize=10, color=C["text"], linespacing=1.35)
    ax.annotate("", xy=(-half - prop_r - 16, 12), xytext=(-half - prop_r - 16, -12), arrowprops={"arrowstyle": "-|>", "color": C["muted"]})
    ax.text(-half - prop_r - 19, 0, "x", ha="right", va="center", color=C["muted"], fontsize=11)
    ax.annotate("", xy=(-half - prop_r - 28, -12), xytext=(-half - prop_r - 4, -12), arrowprops={"arrowstyle": "-|>", "color": C["muted"]})
    ax.text(-half - prop_r - 16, -15, "y (left)", ha="center", va="top", color=C["muted"], fontsize=10)
    ax.set_title("Motor layout, seen from above\nGPIO numbers and directions are Espressif's: check each one with the "
                 "propellers off (docs/05)", fontsize=11)
    lim = half + prop_r + 34
    ax.set_xlim(-lim, lim)
    ax.set_ylim(-lim - 6, lim + 6)
    ax.set_aspect("equal")
    ax.axis("off")
    save(fig, "01-motor-layout")


def box(ax, x, y, w, h, title, lines=(), color=C["board"], text="white") -> None:
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0.02,rounding_size=0.12", facecolor=color, edgecolor="none"))
    ax.text(x + w / 2, y + h - 0.2, title, ha="center", va="top", color=text, fontsize=10, weight="bold")
    for k, line in enumerate(lines):
        ax.text(x + w / 2, y + h - 0.58 - 0.3 * k, line, ha="center", va="top", color=text, fontsize=8.5)


def wire(ax, pts, color, label=None, at=0.5, dy=0.14) -> None:
    xs, ys = zip(*pts, strict=True)
    ax.plot(xs, ys, color=color, lw=2.2, solid_capstyle="round", solid_joinstyle="round")
    if label:
        (x0, y0), (x1, y1) = pts[0], pts[1]
        ax.text(x0 + (x1 - x0) * at, y0 + (y1 - y0) * at + dy, label, ha="center", va="bottom", fontsize=8.5, color=color)


def wiring() -> None:
    fig, ax = plt.subplots(figsize=(13, 8.4))
    box(ax, 5.0, 2.2, 3.0, 4.6, "ESP32-S3 module", ["3.3 V logic", "Wi-Fi access point"])
    # motors on the right
    for i in range(4):
        y = 6.3 - 1.25 * i
        gpio = PINS[f"motor_m{i + 1}_gpio"]
        box(ax, 9.6, y - 0.35, 1.5, 0.8, "MOSFET", color="#495057")
        box(ax, 11.9, y - 0.35, 1.3, 0.8, f"M{i + 1}", color=C["ccw"] if P["motor"][i]["spin"] > 0 else C["cw"])
        wire(ax, [(8.0, y), (9.6, y)], C["sig"], f"GPIO {gpio}, {P["motors"]["pwm_hz"] // 1000} kHz")
        wire(ax, [(11.1, y), (11.9, y)], C["gnd"])
        wire(ax, [(12.55, y + 0.45), (12.55, y + 0.62), (13.45, y + 0.62)], C["power"])
    wire(ax, [(13.45, 6.92), (13.45, 0.9)], C["power"])
    ax.text(13.55, 4.0, "VBAT straight to\nthe motors", fontsize=8.5, color=C["power"], va="center")
    ax.text(12.2, 1.2, "each gate is pulled\nlow by 10 k: an undriven\npin = motor off", fontsize=8.5, color=C["muted"], ha="center", va="top")
    # sensors and LEDs on the left
    box(ax, 1.3, 5.6, 2.2, 1.2, "IMU", ["MPU-6050 class", f"I2C address 0x{P['imu']['i2c_addr']:02X}"], color=C["i2c"])
    wire(ax, [(3.5, 6.45), (5.0, 6.45)], C["i2c"], f"SDA  GPIO {PINS['i2c_sda_gpio']}")
    wire(ax, [(3.5, 5.95), (5.0, 5.95)], C["i2c"], f"SCL  GPIO {PINS['i2c_scl_gpio']}")
    box(ax, 1.3, 3.9, 2.2, 1.2, "LEDs", ["red  green  blue"], color=C["led"])
    wire(ax, [(3.5, 4.5), (5.0, 4.5)], C["led"],
         f"GPIO {PINS['led_red_gpio']}  {PINS['led_green_gpio']}  {PINS['led_blue_gpio']}")
    box(ax, 1.3, 2.2, 2.2, 1.2, "divider", [f"VBAT / {P['battery']['divider_ratio']:g}"], color="#495057")
    wire(ax, [(3.5, 2.8), (5.0, 2.8)], C["sig"], f"ADC  GPIO {PINS['vbat_adc_gpio']}")
    # power along the bottom
    box(ax, 0.2, 0.2, 2.0, 1.2, "1S LiPo", [f"{P['battery']['nominal_v']:g} V", "2-pin PH 2.0 plug"], color=C["power"])
    box(ax, 3.0, 0.2, 2.2, 1.2, "SWITCH LEAD", ["you make this:", "the disarm path"], color="#f4a261", text=C["text"])
    box(ax, 6.0, 0.2, 2.0, 1.2, "battery header", ["2-pin, 2.0 mm"], color="#495057")
    box(ax, 8.8, 0.2, 2.2, 1.2, "3.3 V regulator", ["feeds the module"], color="#495057")
    wire(ax, [(2.2, 0.8), (3.0, 0.8)], C["power"])
    wire(ax, [(5.2, 0.8), (6.0, 0.8)], C["power"])
    wire(ax, [(8.0, 0.8), (8.8, 0.8)], C["power"])
    wire(ax, [(8.0, 0.5), (8.4, 0.5), (8.4, -0.15), (13.45, -0.15), (13.45, 0.9)], C["power"])
    wire(ax, [(9.9, 1.4), (9.9, 1.6), (6.5, 1.6), (6.5, 2.2)], C["power"])
    wire(ax, [(7.0, 1.4), (7.0, 1.52), (1.0, 1.52), (1.0, 2.8), (1.3, 2.8)], C["power"])
    ax.text(6.9, -0.45, "No power switch on the board. USB alone feeds the module, not the motors [measure on the clone].",
            fontsize=9, color=C["text"], ha="center")
    ax.set_title("What is connected to what. The board comes assembled; pins are [measure] until checked (docs/05).", fontsize=11)
    ax.set_xlim(0, 14.9)
    ax.set_ylim(-0.7, 7.3)
    ax.axis("off")
    save(fig, "02-wiring")


def switch_lead() -> None:
    fig, ax = plt.subplots(figsize=(12, 4.2))
    box(ax, 0.2, 1.2, 2.0, 1.6, "1S LiPo", ["its own plug"], color=C["power"])
    box(ax, 3.0, 1.2, 1.5, 1.6, "socket", ["PH 2.0, from", "a connector set"], color="#495057")
    box(ax, 6.2, 2.3, 2.0, 1.3, "SWITCH", ["5 A or more"], color="#f4a261", text=C["text"])
    box(ax, 9.9, 1.2, 1.5, 1.6, "plug", ["PH 2.0, from", "a connector set"], color="#495057")
    box(ax, 12.2, 1.2, 2.2, 1.6, "board", ["battery header"], color=C["board"])
    wire(ax, [(2.2, 2.0), (3.0, 2.0)], C["gnd"])
    wire(ax, [(11.4, 2.0), (12.2, 2.0)], C["gnd"])
    wire(ax, [(4.5, 2.45), (5.3, 2.45), (5.3, 2.95), (6.2, 2.95)], C["power"])
    wire(ax, [(8.2, 2.95), (9.1, 2.95), (9.1, 2.45), (9.9, 2.45)], C["power"])
    wire(ax, [(4.5, 1.55), (9.9, 1.55)], C["gnd"])
    ax.text(7.2, 3.85, "positive (+) wire: cut it, solder the switch in, insulate both joints", ha="center", fontsize=10, color=C["power"])
    ax.text(7.2, 1.15, "negative (-) wire: straight through", ha="center", fontsize=10, color=C["gnd"])
    ax.text(7.2, 0.35, "Keep it under 15 cm in all. Check with a multimeter that + reaches + and - reaches - "
                       "before the board is ever connected:\nPH 2.0 leads are not all wired the same way round.",
            ha="center", fontsize=9.5, color=C["text"])
    ax.set_title("The switch lead: the way to cut power that does not depend on the firmware", fontsize=11)
    ax.set_xlim(0, 14.6)
    ax.set_ylim(0, 4.3)
    ax.axis("off")
    save(fig, "03-switch-lead")


if __name__ == "__main__":
    motor_layout()
    wiring()
    switch_lead()
