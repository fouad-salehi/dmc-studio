# Dynamic Motion Craft Studio
> A modern 2D animation & physics studio built with Rust.

![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-blue)

DMC Studio (Dynamic Motion Craft) lets you create shapes, drop them, smash them together, and watch real physics — without writing code.

## Screenshots

<p align="center">
  <img src="docs/00.png" alt="DMC Studio main window" width="32%" style="border-radius: 12px;" />
  <img src="docs/01.png" alt="DMC Studio editor view" width="32%" style="border-radius: 12px;" />
  <img src="docs/02.png" alt="DMC Studio physics simulation" width="32%" style="border-radius: 12px;" />
</p>

## Documentation

Full documentation is in the [book/](book/) directory, built with [mdBook](https://rust-lang.github.io/mdBook/).

```bash
cd book
mdbook serve --open
```

Or read the source directly:
- [Getting Started](book/src/getting-started/install.md)
- [Interface Tour](book/src/interface/tour.md)
- [Physics Guide](book/src/physics/body-types.md)

## Quick Start

```bash
git clone https://github.com/fouad-salehi/dmc-studio.git
cd dmc-studio
cargo run
```

## Author

[**Fouad Salehi**](https://github.com/fouad-salehi)

## License

MIT — see [LICENSE](LICENSE).
