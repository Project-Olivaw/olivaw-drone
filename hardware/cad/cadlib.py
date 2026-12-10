"""Shared by the CAD scripts: params.toml, the levels derived from it, and three solid helpers.

Two frames are used. The BODY frame is the drone's own: origin at the centre of the PCB on its top
face, x forward, y left, z up. The WORLD frame is the rig's: origin on the table under the centre,
pivot axis along x at z = rig.axis_height_mm. `to_world` moves a body-frame solid onto the rig.
"""
import math
import pathlib
import tomllib

import cadquery as cq

HERE = pathlib.Path(__file__).parent
P = tomllib.loads((HERE.parent / "params.toml").read_text())
FR, MO, PR, BA, GU, RG, PT, BR = (P[k] for k in ("frame", "motors", "props", "battery", "guard", "rig", "print", "bearing"))

# Tolerances shared by all parts (the only numbers typed in the CAD scripts).
OVERLAP = 0.2          # how far touching features are pushed into each other so unions are solid
SCREW_HEAD_D = 5.7     # M3 button head
SCREW_HEAD_H = 1.65
INSERT_D = 4.6
INSERT_L = 5.7

HALF = FR["motor_square_mm"] / 2                 # motor centre offset along x and along y
MOTORS = [(m["name"], m["sign_xy"][0] * HALF, m["sign_xy"][1] * HALF, m["spin"]) for m in P["motor"]]
PROP_R = PR["diameter_mm"] / 2
HOOP_R_IN = PROP_R + GU["prop_clearance_mm"]
HOOP_R_OUT = HOOP_R_IN + GU["wall_mm"]
Z_PCB_BOTTOM = -FR["pcb_thickness_mm"]
Z_HOOP0 = -GU["below_pcb_mm"]                    # underside of the guard, body frame
Z_HOOP1 = Z_HOOP0 + GU["bottom_hoop_height_mm"]
Z_TOP1 = PR["hub_above_pcb_mm"] + PR["thickness_mm"] / 2 + GU["above_prop_mm"]
Z_TOP0 = Z_TOP1 - GU["top_hoop_height_mm"]

H = RG["axis_height_mm"]                         # pivot height, world frame
BODY_Z = H - P["mass"]["cg_above_pcb_mm"]        # world z of the body origin: the CG sits on the pivot
Z_DECK1 = BODY_Z + Z_PCB_BOTTOM - RG["pad_thickness_mm"]     # top of the cradle deck
Z_DECK0 = Z_DECK1 - RG["spine_height_mm"]
UP_X = RG["upright_x_mm"]                        # centre plane of an upright
UP_X0 = UP_X - RG["upright_thickness_mm"] / 2    # its inner face
UP_X1 = UP_X + RG["upright_thickness_mm"] / 2
PLATE_X1 = UP_X0 - 1.0                           # outer face of a cradle end plate (1 mm boss to the bearing)
PLATE_X0 = PLATE_X1 - RG["end_plate_thickness_mm"]
STOP_HALF_DEG = RG["stop_angle_deg"] + math.degrees(
    math.asin((RG["stop_peg_diameter_mm"] / 2 + 0.3) / RG["stop_peg_radius_mm"]))
SEAT_D = BR["od_mm"] - BR["press_fit_undersize_mm"]


def box(x0, x1, y0, y1, z0, z1):
    return cq.Workplane("XY").box(x1 - x0, y1 - y0, z1 - z0, centered=False).translate((x0, y0, z0))


def cyl_z(x, y, z0, z1, d):
    return cq.Workplane("XY").circle(d / 2).extrude(z1 - z0).translate((x, y, z0))


def cyl_x(x0, x1, y, z, d):
    return cq.Workplane("YZ").circle(d / 2).extrude(x1 - x0).translate((x0, y, z))


def tube_x(x0, x1, y, z, d_out, d_in):
    return cq.Workplane("YZ").circle(d_out / 2).circle(d_in / 2).extrude(x1 - x0).translate((x0, y, z))


def to_world(solid):
    return solid.translate((0, 0, BODY_Z))


def roll(solid, deg):
    """Rotate about the pivot axis, as the rig lets the drone do."""
    return solid.rotate((0, 0, H), (1, 0, H), deg)       # two points on the axis


def volume_cm3(solid):
    return solid.val().Volume() / 1000.0
