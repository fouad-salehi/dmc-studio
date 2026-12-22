# Dynamic Motion Craft Studio

> A modern 2D animation & physics studio built with Rust.

![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-blue)
![Status](https://img.shields.io/badge/status-alpha-orange)

DMC Studio (Dynamic Motion Craft) lets you create shapes, drop them, smash them together, and watch real physics — without writing code. Build scenes, animate with keyframes, add cinematic effects, and export your work.

## Features

- **Physics simulation** — rigid bodies, mass, friction, restitution, damping, gravity, forces and impulses, with a fixed timestep for deterministic playback.
- **Animation** — timeline and keyframes, easing curves, and seamless combining of physics with keyframe animation.
- **Cinematic effects** — camera, particles, fade and flash, glow and shadows, text, and motion blur.
- **Visual debugging** — inspect bodies, contacts, and forces directly in the viewport.
- **Project workflow** — scenes, assets, undo/redo, and transform tools.
- **Export** — publish your scenes (browser playback is on the roadmap).

## Screenshots

<p align="center">
  <img src="docs/00.png" alt="DMC Studio main window" width="32%" style="border-radius: 12px;" />
  <img src="docs/01.png" alt="DMC Studio editor view" width="32%" style="border-radius: 12px;" />
  <img src="docs/02.png" alt="DMC Studio physics simulation" width="32%" style="border-radius: 12px;" />
</p>

## Quick Start

### Prerequisites

- [Rust](https://rustup.rs/) (stable toolchain)
- A GPU/driver with Vulkan, Metal, or DX12 support (required by the renderer)

### Install and run

```bash
git clone https://github.com/fouad-salehi/dmc-studio.git
cd dmc-studio
cargo run
```

For a first walkthrough, see [Your First Five Minutes](book/src/getting-started/first-five-minutes.md).

## Documentation

Full documentation lives in the [book/](book/) directory and is built with [mdBook](https://rust-lang.github.io/mdBook/).

```bash
cd book
mdbook serve --open
```

The book covers:

- **Getting Started** — [Install and Run](book/src/getting-started/install.md), [Your First Five Minutes](book/src/getting-started/first-five-minutes.md)
- **The Interface** — [Interface Tour](book/src/interface/tour.md), [Transform Tools](book/src/interface/tools.md), [Undo and Redo](book/src/interface/undo-redo.md)
- **Projects and Files** — [Projects](book/src/project/projects.md), [Scenes and Assets](book/src/project/scenes-assets.md)
- **Core Concepts** — [Coordinates and Units](book/src/concepts/coordinates-units.md), [Scenes and Objects](book/src/concepts/scene-objects.md)
- **Physics** — [Body Types](book/src/physics/body-types.md), [Mass, Friction and Restitution](book/src/physics/mass-friction-restitution.md), [Damping and Gravity](book/src/physics/damping-gravity.md), [Force and Impulse](book/src/physics/impulse.md), [The Fixed Timestep](book/src/physics/fixed-timestep.md), [Play, Pause and Stop](book/src/physics/playback.md), [Visual Debugging](book/src/physics/debugging.md)
- **Animation** — [Timeline and Keyframes](book/src/animation/timeline-keyframes.md), [Easing](book/src/animation/easing.md), [Combining Physics and Keyframes](book/src/animation/physics-and-keyframes.md)
- **Cinematic Effects** — [Camera](book/src/effects/camera.md), [Particles](book/src/effects/particles.md), [Fade and Flash](book/src/effects/fade-flash.md), [Glow and Shadows](book/src/effects/glow-shadows.md), [Text](book/src/effects/text.md), [Motion Blur](book/src/effects/motion-blur.md)
- **Export and Publishing** — [Export](book/src/export/export.md)
- **Reference** — [Keyboard Shortcuts](book/src/reference/shortcuts.md), [Glossary](book/src/reference/glossary.md)

## Roadmap

- [ ] Running scenes in the browser
- [ ] Additional animation interpolation modes
- [ ] Expanded troubleshooting guide

## Contributing

Issues and pull requests are welcome. If you plan to make a larger change, please open an issue first to discuss it.

## Author

[**Fouad Salehi**](https://github.com/fouad-salehi)

## License

MIT — see [LICENSE](LICENSE).