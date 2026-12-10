# drone-sim

The model the Olivaw Drone's flight controller was designed on. Python 3.12 with uv.

```sh
uv run drone design        # gains and stability margins, from hardware/params.toml
uv run drone codegen       # writes firmware/drone-params/src/lib.rs
uv run drone fixtures      # writes fixtures/*.json (protocol frames, mixer cases)
uv run drone fly           # closed-loop scenarios with the firmware's own core in the loop; plots in out/
uv run drone link --help   # talk to the real drone over Wi-Fi UDP (monitor, motor test, rig step)
uv run pytest              # everything; -k "not sitl" skips the tests that build the Rust core
```

Guide: [`docs/02-simulate.md`](../docs/02-simulate.md). Maths: [`docs/derivations/`](../docs/derivations/).
