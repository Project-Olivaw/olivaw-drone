# Simulator, controller design and bench ground station

Python 3.12 with uv. See [`docs/09-simulation.md`](../docs/09-simulation.md).

```sh
uv sync
uv run drone design            # gains and margins from hardware/params.toml
uv run drone codegen           # firmware/drone-params/src/lib.rs
uv run drone fixtures          # fixtures/proto.json, fixtures/mixer.json
uv run drone check             # fail if either is stale
uv run drone report --plots    # closed-loop scenarios against the firmware core
uv run drone gcs monitor       # the real drone, on its Wi-Fi: telemetry only
uv run pytest && uv run ruff check .
```

Everything here runs on guessed parameters until the kit is measured.
