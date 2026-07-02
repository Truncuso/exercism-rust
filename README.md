# Rust — Exercism track

My solutions to the [Rust track](https://exercism.org/tracks/rust) on [Exercism](https://exercism.org).
A public showcase of what I'm learning in Rust.

## Layout
Each exercise is one folder (`<exercise-slug>/`, e.g. `hello-world/`, `leap/`) — a Cargo
library with tests in `tests/` and my solution in `src/lib.rs`. Exercises land here via the
Exercism CLI.

## Setup (one-time)
```bash
# 1. Install the CLI:       https://exercism.io/install
# 2. Get your token:        https://exercism.org/settings/api_cli_token
# 3. Point the workspace at this repo's parent, so downloads land inside it:
exercism configure --token=<YOUR_TOKEN> --workspace=/home/cunger/00_Learning/03_Tutorials_and_Experiments
# 4. Fetch, solve, submit:
exercism download --exercise=hello-world --track=rust
cd hello-world && cargo test
exercism submit hello-world/src/lib.rs
```

## Conventions
- Solutions committed per exercise; build output ignored (`target/`).
- Notes on tricky exercises go in `<exercise>/NOTES.md`.
