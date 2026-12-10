"""The propeller cage and the fit test piece. Body frame (see cadlib)."""
import math

import cadquery as cq

from cadlib import (GU, HALF, HOOP_R_IN, HOOP_R_OUT, INSERT_D, MO, OVERLAP, PT, SEAT_D, Z_HOOP0, Z_HOOP1,
                    Z_TOP0, Z_TOP1, BR, box, cyl_z)

CLIP_R_IN = (MO["can_diameter_mm"] - GU["clip_grip_mm"]) / 2
CLIP_R_OUT = CLIP_R_IN + GU["clip_wall_mm"]


def _hoop(z0, z1):
    return cq.Workplane("XY").circle(HOOP_R_OUT).circle(HOOP_R_IN).extrude(z1 - z0).translate((0, 0, z0))


def _wedge(half_deg, z0, z1, reach=60.0):
    """A triangle pointing along +x from the origin, half_deg each side."""
    a = math.radians(half_deg)
    pts = [(0, 0), (reach * math.cos(a), -reach * math.sin(a)), (reach * math.cos(a), reach * math.sin(a))]
    return cq.Workplane("XY").polyline(pts).close().extrude(z1 - z0).translate((0, 0, z0))


def clip(z0):
    """A C-shaped ring that snaps onto a motor can from the side. Open towards +x, centred on the origin."""
    ring = cq.Workplane("XY").circle(CLIP_R_OUT).circle(CLIP_R_IN).extrude(GU["clip_height_mm"]).translate((0, 0, z0))
    return ring.cut(_wedge(GU["clip_opening_deg"] / 2, z0 - 1, z0 + GU["clip_height_mm"] + 1))


def ring_unit():
    """One cage, centred on the origin, with the PCB arm arriving from +x (the inward diagonal).
    Bottom hoop under the arm, top hoop above the propeller, posts between them, a clip on the motor can."""
    w, sp = GU["post_width_mm"], GU["spoke_width_mm"]
    # The cage goes on from below, so the top hoop is open where the PCB arm has to pass through it.
    gap = GU["arm_gap_deg"] / 2 - math.degrees(w / 2 / HOOP_R_IN)
    top = _hoop(Z_TOP0, Z_TOP1).cut(_wedge(gap, Z_TOP0 - 1, Z_TOP1 + 1))
    solid = _hoop(Z_HOOP0, Z_HOOP1).union(top).union(clip(Z_HOOP0))
    for ang in (180.0, 90.0, -90.0):                   # between posts, away from the arm and the PCB feet
        spoke = box(CLIP_R_IN + GU["clip_wall_mm"] / 2, HOOP_R_IN + GU["wall_mm"] / 2, -sp / 2, sp / 2, Z_HOOP0, Z_HOOP1)
        solid = solid.union(spoke.rotate((0, 0, 0), (0, 0, 1), ang))
    step = GU["post_every_deg"]
    k = 0
    while k * step < 360.0 - 1e-6:
        ang = k * step + step / 2
        k += 1
        off = min(ang, 360.0 - ang)                    # angle away from the arm direction
        if off < GU["arm_gap_deg"] / 2:
            continue                                   # the arm passes here
        post = box(HOOP_R_IN, HOOP_R_OUT, -w / 2, w / 2, Z_HOOP1 - OVERLAP, Z_TOP0 + OVERLAP)
        solid = solid.union(post.rotate((0, 0, 0), (0, 0, 1), ang))
    return solid


def guard():
    """Four cages joined by four bars at the level of the top hoops. One printed part."""
    unit = ring_unit().rotate((0, 0, 0), (0, 0, 1), 225.0).translate((HALF, HALF, 0))   # front left: arm towards the centre
    solid = unit
    for quarter in (90.0, 180.0, 270.0):
        solid = solid.union(unit.rotate((0, 0, 0), (0, 0, 1), quarter))
    reach = HALF - HOOP_R_IN - GU["wall_mm"] / 2       # the bars end inside the hoop walls
    b, z0 = GU["bridge_width_mm"] / 2, Z_TOP1 - 2.0
    for s in (1, -1):
        solid = solid.union(box(-reach, reach, s * HALF - b, s * HALF + b, z0, Z_TOP1))
        solid = solid.union(box(s * HALF - b, s * HALF + b, -reach, reach, z0, Z_TOP1))
    return solid


def fit_test():
    """Bearing seat, insert hole and motor clip on one small piece. Own frame, flat on z = 0."""
    block = box(0, 34, 0, 16, 0, 8)
    block = block.cut(cyl_z(9, 8, 8 - BR["width_mm"], 9, SEAT_D)).cut(cyl_z(9, 8, -1, 9, 6.2))
    block = block.cut(cyl_z(25, 8, 8 - PT["insert_depth_mm"], 9, PT["insert_hole_mm"]))
    c = clip(0).translate((34 + CLIP_R_OUT + 3, 8, 0))             # open away from the block
    tab = box(34 - OVERLAP, 34 + 3 + GU["clip_wall_mm"] / 2, 7, 9, 0, 2)
    return block.union(tab).union(c)


def insert_boss_ok():
    return PT["insert_boss_mm"] >= 2 * INSERT_D - 1e-9
