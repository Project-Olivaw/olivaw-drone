"""`uv run drone <command>`: design, generate, simulate, and the bench ground station."""

from __future__ import annotations

import argparse
import sys

from drone_sim import FIXTURES, codegen, fixtures
from drone_sim.design import design, report
from drone_sim.params import load


def cmd_design(_: argparse.Namespace) -> int:
    p = load()
    g = design(p)
    ixx, iyy, izz = p.inertia_kg_m2
    print(f"mass {p.mass_kg * 1000:.1f} g   inertia {ixx:.3e} {iyy:.3e} {izz:.3e} kg m^2   hover at {p.hover_fraction:.3f} of full thrust")
    print(f"rate  kp {g.rate_kp:.2f}  ki {g.rate_ki:.1f}  kd {g.rate_kd:.3f}   yaw kp {g.yaw_kp:.2f} ki {g.yaw_ki:.2f}"
          f"   angle kp {g.angle_kp:.2f}")
    need_pm, need_gm = p["control"]["phase_margin_min_deg"], p["control"]["gain_margin_min_db"]
    ok = True
    for name, m in report(p).items():
        good = m.phase_deg >= need_pm and m.gain_db >= need_gm
        ok &= good
        print(f"  {name:<28} crossover {m.crossover_rad_s:6.1f} rad/s  phase margin {m.phase_deg:5.1f} deg  "
              f"gain margin {m.gain_db:5.1f} dB  {'ok' if good else 'LOW'}")
    return 0 if ok else 1


def cmd_codegen(_: argparse.Namespace) -> int:
    codegen.main()
    return 0


def cmd_fixtures(_: argparse.Namespace) -> int:
    fixtures.main()
    return 0


def cmd_check(_: argparse.Namespace) -> int:
    """Fail if the generated files are not what params.toml gives now."""
    stale = []
    if codegen.OUT.read_text() != codegen.render(load()):
        stale.append(str(codegen.OUT))
    stale += [name for name, text in fixtures.render().items() if (FIXTURES / name).read_text() != text]
    for name in stale:
        print(f"stale: {name} (run `uv run drone codegen` and `uv run drone fixtures`)")
    return 1 if stale else 0


def cmd_report(args: argparse.Namespace) -> int:
    from drone_sim import plots, scenarios

    for name, run in scenarios.ALL.items():
        if args.only and name not in args.only:
            continue
        result = run()
        print(result.name)
        for key, value in result.numbers.items():
            print(f"    {key:<30} {value:.3f}" if isinstance(value, float) else f"    {key:<30} {value}")
        if args.plots:
            print(f"    plot: {plots.save(name, result)}")
    return 0


def cmd_gcs(args: argparse.Namespace) -> int:
    from drone_sim import gcs

    link = gcs.Link(args.host)
    if args.action == "monitor":
        gcs.monitor(link, args.seconds)
    elif args.action == "stop":
        link.stop()
    elif args.action == "motor":
        gcs.motor_test(link, args.motor, args.permille, args.ms)
    elif args.action == "rig":
        gcs.rig(link, args.cap, args.roll, args.seconds, args.step)
    return 0


def main() -> None:
    ap = argparse.ArgumentParser(prog="drone")
    sub = ap.add_subparsers(dest="command", required=True)
    sub.add_parser("design", help="gains and stability margins from params.toml").set_defaults(fn=cmd_design)
    sub.add_parser("codegen", help="write firmware/drone-params/src/lib.rs").set_defaults(fn=cmd_codegen)
    sub.add_parser("fixtures", help="write fixtures/*.json").set_defaults(fn=cmd_fixtures)
    sub.add_parser("check", help="fail if generated files are stale").set_defaults(fn=cmd_check)
    rep = sub.add_parser("report", help="fly every scenario against the firmware core")
    rep.add_argument("only", nargs="*")
    rep.add_argument("--plots", action="store_true", help="save a PNG per scenario in sim/out/")
    rep.set_defaults(fn=cmd_report)
    g = sub.add_parser("gcs", help="bench ground station for the real drone (never free flight)")
    g.add_argument("action", choices=["monitor", "stop", "motor", "rig"])
    g.add_argument("--host", default=None)
    g.add_argument("--seconds", type=float, default=10.0)
    g.add_argument("--motor", type=int, default=1, choices=[0, 1, 2, 3, 4], help="1 to 4, 0 for all")
    g.add_argument("--permille", type=int, default=100)
    g.add_argument("--ms", type=int, default=1000)
    g.add_argument("--cap", type=int, default=load()["safety"]["rig_throttle_cap_permille"])
    g.add_argument("--roll", type=float, default=0.0)
    g.add_argument("--step", type=float, default=0.0, help="add this many degrees halfway through")
    g.set_defaults(fn=cmd_gcs)
    args = ap.parse_args()
    sys.exit(args.fn(args))


if __name__ == "__main__":
    main()
