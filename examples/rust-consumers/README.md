# Rust consumers

This fixture demonstrates an ordinary egui UI and a minimal Bevy app using the same generated dependency-free Rust lookup. Both are executed in CI on Linux, macOS and Windows; no native window, renderer, GPU or physical display is needed. This verifies egui's actual text-layout/paint output and Bevy's real App/ECS schedule updating native Bevy UI Text components, not native GPU output, OS installation packaging, or Bevy's renderer layout/rasterization.

From the repository root:

```sh
cargo run --locked -- export examples/painting examples/rust-consumers/generated fr --drafts
cargo run --locked --manifest-path examples/rust-consumers/Cargo.toml
```

The CLI generates `generated/messages.rs`. The demo changes locale on one egui context and one Bevy app, asserting translated labels, parent-locale fallback, source fallback, unknown IDs, distinct/stable egui widget IDs even with identical translated captions, stable Bevy entity/message IDs and named argument substitution. The application still owns placeholder formatting; this single named argument example uses `replace`, not a general formatting grammar.

The framework fixture's dependencies are intentionally separate from Anagoge itself. The released CLI does not embed egui or Bevy.
