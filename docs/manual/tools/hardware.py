"""Parts for the pictures that the assembly STEP does not carry: the fit test piece on the bench,
with a bearing, an insert and a motor next to it."""
import os

import pyvista as pv

import kit_hardware as kh

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))


def extra(parts):
    out = {}
    stl = os.path.join(ROOT, "hardware", "cad", "stl", "fit_test.stl")
    if os.path.exists(stl):
        out["fit_test_1"] = pv.read(stl).triangulate()
        out["brg_fit"] = kh.cyl((9, 8, 4), (9, 8, 8), 10.0)
        out["ins_fit"] = kh.insert((25, 8, 8), (0, 0, -1))
        out["ref_motor_fit"] = kh.cyl((41.65, 8, -6), (41.65, 8, 14), 7.0)
    return out
