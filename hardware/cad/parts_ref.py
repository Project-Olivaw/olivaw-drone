"""Bought parts as plain reference bodies: the drone itself (body frame) and the rig hardware (world frame).

Nothing here is printed. The drone model is a drawing aid built from params.toml: it is as right as
those numbers are, and most of them are still tagged [measure].
"""
import math

from cadlib import (BA, BODY_Z, FR, H, HALF, INSERT_D, INSERT_L, MO, MOTORS, PLATE_X0, PR, PROP_R, PT, RG,
                    SCREW_HEAD_D, SCREW_HEAD_H, UP_X0, Z_DECK0, Z_DECK1, Z_PCB_BOTTOM, BR, box, cyl_x, cyl_z, tube_x)
from parts_rig import BALLAST_X, BASE_T, FOOT_HOLE_X, FOOT_HOLE_Y, SLOT_Y

MODULE = (18.0, 25.5, 3.1)          # ESP32-S3-WROOM-1 outline from its datasheet; [measure] which module the clone has
MODULE_X = -6.0                     # antenna towards the tail, as on Espressif's board
FOOT_INBOARD = 7.0                  # [measure] the foot plate stands this far towards the centre from the motor axis


def pcb_frame():
    """Central board and four arms as one solid."""
    c, t, w = FR["core_size_mm"] / 2, FR["pcb_thickness_mm"], FR["arm_width_mm"] / 2
    solid = box(-c, c, -c, c, -t, 0)
    reach = math.hypot(HALF, HALF) + w
    for ang in (45.0, 135.0, 225.0, 315.0):
        arm = box(0, reach, -w, w, -t, 0).rotate((0, 0, 0), (0, 0, 1), ang)
        solid = solid.union(arm)
    for _, x, y, _ in MOTORS:
        solid = solid.cut(cyl_z(x, y, -t - 1, 1, MO["can_diameter_mm"] + 0.4))
    return solid


def drone_bodies():
    """name -> solid in the body frame."""
    out = {"pcb_frame_1": pcb_frame()}
    mx, my, mz = MODULE
    out["blk_module"] = box(MODULE_X - mx / 2, MODULE_X + mx / 2, -my / 2, my / 2, 0, mz)
    bx, by, bz = BA["size_mm"]
    top = BA["top_above_pcb_mm"]
    out["bat_pack"] = box(-bx / 2, bx / 2, -by / 2, by / 2, top - bz, top)
    out["blk_bat_plug"] = box(-FR["core_size_mm"] / 2, -FR["core_size_mm"] / 2 + 5, -4, 4, 0, 5)   # PH header at the tail
    z1 = MO["can_top_above_pcb_mm"]
    z0 = z1 - MO["can_length_mm"]
    hub = PR["hub_above_pcb_mm"]
    for k, (_, x, y, spin) in enumerate(MOTORS, 1):
        out[f"ref_motor_{k}"] = cyl_z(x, y, z0, z1, MO["can_diameter_mm"])
        out[f"ref_shaft_{k}"] = cyl_z(x, y, z1, hub + 1.5, MO["shaft_diameter_mm"] + 0.4)
        blade = box(-PROP_R, PROP_R, -3, 3, hub - 0.6, hub + 0.6).union(cyl_z(0, 0, hub - 1.5, hub + 1.5, 4.0))
        out[f"ref_prop_{k}"] = blade.rotate((0, 0, 0), (0, 0, 1), 20.0 + 70.0 * spin).translate((x, y, 0))
        # PCB foot: a plate across the arm, just inboard of the motor
        d = math.hypot(x, y)
        ux, uy = x / d, y / d
        ft, fw = FR["foot_size_mm"]
        foot = box(-ft / 2, ft / 2, -fw / 2, fw / 2, Z_PCB_BOTTOM - FR["foot_height_mm"], Z_PCB_BOTTOM)
        foot = foot.rotate((0, 0, 0), (0, 0, 1), math.degrees(math.atan2(uy, ux)))
        out[f"pcb_foot_{k}"] = foot.translate((x - ux * FOOT_INBOARD, y - uy * FOOT_INBOARD, 0))
    return out


def prop_discs():
    """The volume each propeller sweeps (not in the assembly: used by the clearance check)."""
    hub, t = PR["hub_above_pcb_mm"], PR["thickness_mm"]
    return {f"disc_{k}": cyl_z(x, y, hub - t / 2, hub + t / 2, PR["diameter_mm"]) for k, (_, x, y, _) in enumerate(MOTORS, 1)}


def screw_x(x_head, length, outward):
    """M3 button head along x. `x_head` is the seat under the head, `outward` is +1 or -1 (where the head points)."""
    a, b = sorted((x_head, x_head + outward * SCREW_HEAD_H))
    c, d = sorted((x_head, x_head - outward * length))
    return cyl_x(a, b, 0, H, SCREW_HEAD_D).union(cyl_x(c, d, 0, H, 3.0))


def screw_z(x, y, z_head, length, up):
    """M3 button head along z. `up` = +1: the head is above the seat and the thread goes down."""
    a, b = sorted((z_head, z_head + up * SCREW_HEAD_H))
    c, d = sorted((z_head, z_head - up * length))
    return cyl_z(x, y, a, b, SCREW_HEAD_D).union(cyl_z(x, y, c, d, 3.0))


def rig_hardware():
    """name -> solid in the world frame: bearings, screws, inserts, the ballast screw and the strap."""
    out = {}
    for k, s in enumerate((1, -1), 1):
        x0, x1 = sorted((s * UP_X0, s * (UP_X0 + BR["width_mm"])))
        out[f"brg_623_{k}"] = tube_x(x0, x1, 0, H, BR["od_mm"], BR["bore_mm"])
        out[f"scr12_axle_{k}"] = screw_x(s * (UP_X0 + BR["width_mm"]), 12.0, s)
        a, b = sorted((s * UP_X0, s * (UP_X0 - INSERT_L)))
        out[f"ins_axle_{k}"] = cyl_x(a, b, 0, H, INSERT_D)
    k = 0
    for sx in (1, -1):
        for sy in (1, -1):
            k += 1
            x, y = sx * FOOT_HOLE_X, sy * FOOT_HOLE_Y
            out[f"scr8_base_{k}"] = screw_z(x, y, 2.0, 8.0, -1)
            out[f"ins_base_{k}"] = cyl_z(x, y, BASE_T, BASE_T + INSERT_L, INSERT_D)
    out["ins_ballast"] = cyl_z(BALLAST_X, 0, Z_DECK0, Z_DECK0 + INSERT_L, INSERT_D)
    out["scr16_ballast"] = screw_z(BALLAST_X, 0, Z_DECK0 - RG["ballast_drop_mm"], 16.0, -1)
    # hook-and-loop strap over the battery, through both slots and under the deck
    t, w = 0.8, 5.0
    top = BODY_Z + BA["top_above_pcb_mm"]
    strap = box(-w, w, -SLOT_Y - t / 2, SLOT_Y + t / 2, top, top + t)
    for sy in (1, -1):
        strap = strap.union(box(-w, w, sy * SLOT_Y - t / 2, sy * SLOT_Y + t / 2, Z_DECK0 - t, top + t))
    strap = strap.union(box(-w, w, -SLOT_Y - t / 2, SLOT_Y + t / 2, Z_DECK0 - t - 0.01, Z_DECK0 - 0.01))
    out["stp_strap"] = strap
    return out


assert PT["insert_depth_mm"] <= Z_DECK1 - Z_DECK0 + 1e-9, "the ballast insert must fit the deck"
assert PLATE_X0 > 0
