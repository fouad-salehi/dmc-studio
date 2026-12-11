# Install and Run

DMC Studio is written in Rust and runs from source.

## Requirements

- **Rust** with `cargo`. Install it from [rustup.rs](https://rustup.rs) and confirm it works:

  ```bash
  cargo --version
  ```

- **Operating system build tools.** On Windows, the Visual Studio Build Tools (the Rust installer asks for them). On Linux you usually need graphics development packages such as `libx11-dev`, `libxi-dev` and `libgl1-mesa-dev`.

- **ffmpeg** (optional). Only needed to export MP4 and WebM videos. See [Export](../export/export.md).

## Run

Inside the project folder:

```bash
cargo run
```

The first build takes a few minutes because every dependency, including the physics engine and the UI library, is compiled. Later runs are fast.

If the scene has many objects and the simulation feels slow, run the optimized build:

```bash
cargo run --release
```

Exports are also much faster with `--release`.

## Run the Tests

```bash
cargo test
```

The tests check that important parts, such as the physics, the timeline and the export code, behave correctly.

## Run This Book

```bash
cargo install mdbook
mdbook serve book --open
```

## Common Mistakes

- **Compile errors after updating libraries:** the physics engine version is pinned to `0.22` on purpose. Other versions use different names and function signatures.
- **The window does not open on Linux:** one of the graphics packages above is probably missing. The error message names the missing package.
- **MP4 export says ffmpeg was not found:** install ffmpeg and add it to your `PATH`.