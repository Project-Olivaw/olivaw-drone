# CLAUDE.md: olivaw-drone

> ESP32-S3 micro quadcopter (ESP-Drone clone kit). Stage 0: fly the stock firmware. Stage 1: our
> own Rust flight controller, simulated and then tethered. Public repo; guide in `docs/`.
> Standard: `../olivaw-makerkit/docs/robot-repo.md`.

## Honesty
- Status: designed and simulated, not built. Keep the README status line true.
- Anything not measured on the real kit carries `[measure]` in `hardware/params.toml`. Never
  invent a pin, a part number, a link or a measurement. The exact clone is unknown until it arrives.
- Simulation numbers are simulation numbers. Say so wherever they are quoted.

## The contract
- `hardware/params.toml` is the single source of truth. Firmware constants are generated:
  `cd sim && uv run drone codegen` writes `firmware/drone-params/src/lib.rs`. Never hand-edit it.
- Gains are designed in `sim/src/drone_sim/design.py` from the model and exported by codegen.
  Change a requirement in `[control]`, not a gain.
- The wire protocol (`docs/protocol.md`) is pinned by `fixtures/proto.json`; the mixer by
  `fixtures/mixer.json`. `uv run drone fixtures` writes them; Python and Rust both assert them.
- Frames: body x forward, y left, z up. Roll about +x (left side up positive), pitch about +y
  (nose down positive), yaw about +z (counter-clockwise from above). Motors: M1 front right,
  M2 back right, M3 back left, M4 front left.

## Rules
- Safety contract: `firmware/drone-core/tests/safety.rs`. Safe means all four motors at zero duty.
  Never weaken it. Propellers off for any firmware test that is not a thrust test. Our firmware
  never flies free before the tethered bench passes; this repo has no free-flight ground station.
- Firmware: logic in host-tested `no_std` crates (`drone-{control,proto,imu,core}`), `forbid(unsafe)`,
  no unwrap/expect/panic outside tests, units in names, files around 300 lines. `drone-board` and
  `drone-fw` only own hardware. esp-* crates pinned as one set (the same as lazaro).
- Each controller has a page in `docs/derivations/` and a test on a number worked there.
- Sim: uv, Python 3.12, ruff, pytest. The SITL runs the firmware's own core (`drone-sitl`).
- CAD is CadQuery (`hardware/cad/`), dimensions from `params.toml`, self-checking.
- Do not vendor Espressif's ESP-Drone code (GPL-3.0): document how to use it.
- No emojis. English. `./scripts/verify.sh` green before anything is called done.
- Commits as Youngermaster, branch `master`, no AI trailers.

## Commands
```sh
./scripts/verify.sh
cd sim && uv run drone design | codegen | fixtures | check | report [--plots] | gcs ...
cd firmware && cargo test && cargo clippy --all-targets -- -D warnings
cd firmware/drone-fw && . ~/export-esp.sh && cargo build --release
cd hardware/cad && ./cad.sh
cd docs/manual && LATEX_IMAGE=cv-latex-es ./build.sh
cd video && pnpm verify     # never ./render.sh here: full renders are done centrally
```
