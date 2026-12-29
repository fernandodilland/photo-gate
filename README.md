# photo-gate

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![crates.io downloads](https://img.shields.io/crates/d/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![docs.rs](https://img.shields.io/docsrs/photo-gate?style=social&logo=docsdotrs)](https://docs.rs/photo-gate)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/photo-gate/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/photo-gate/actions/workflows/ci.yml)

Tell blurry, dark, washed-out, tiny or over-compressed photos apart from usable
ones, without a model or a reference image.

Use it in an upload form to ask for a better photo while the person still has
the camera in hand.

## Usage

```sh
cargo add photo-gate
```

```rust,no_run
use photo_gate::Gate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let photo = image::open("upload.jpg")?;
    let report = Gate::new().check_image(&photo).ok_or("the image is empty")?;

    for issue in report.issues() {
        println!("{issue}"); // "the photo is blurry"
    }
    Ok(())
}
```

Or try it on files of your own:

```sh
cargo run --release --example check -- *.jpg
```

## Checks and default limits

| Issue | Metric | Limit |
|---|---|---|
| Too small | shortest side in pixels | at least 480 |
| Blurry | Crété's blur effect, from 0 (sharp) to 1 | at most 0.6 |
| Underexposed | brightness exceeded by 1% of pixels | at least 80 |
| Overexposed | brightness not reached by 1% of pixels | at most 175 |
| Low contrast | difference between those two | at least 40 |
| Blocky | steps between 8x8 blocks against steps inside them | at most 1.8 |

Every limit can be changed. `Metrics` can be stored and judged again later with
other limits.

## How the limits were chosen

They were set by altering six photos from
[scikit-image](https://github.com/scikit-image/scikit-image/tree/v0.24.0/skimage/data)
(`astronaut`, `camera`, `chelsea`, `coffee`, `motorcycle_left` and `rocket`,
between 451 and 741 pixels wide). Ranges are over the six photos:

| Photo | Blur | | Photo | Blockiness |
|---|---|---|---|---|
| Original | 0.18 – 0.35 | | JPEG quality 90 | 1.05 – 1.13 |
| Gaussian blur, σ = 1 | 0.32 – 0.53 | | JPEG quality 50 | 1.31 – 1.71 |
| Gaussian blur, σ = 2 | 0.57 – 0.71 | | JPEG quality 20 | 1.66 – 2.47 |
| Gaussian blur, σ = 3 | 0.69 – 0.80 | | JPEG quality 10 | 2.14 – 3.63 |

That is a small sample. If you have photos you already accepted and rejected,
measure them and set your own limits.

## Limitations

- **Noise hides blur.** With σ = 3 and mild noise, blur fell to 0.19 – 0.45 and
  the photos passed.
- **Enlarged photos are not detected reliably.** At four times the size, blur was
  only 0.24 – 0.56.
- **A deliberate effect can look like a defect**, such as fog, or a white product
  on white. Raise `max_shadows` for the latter.
- **Blockiness needs the original file.** Resizing or cropping moves the grid.

## Features

| Feature | Default | Adds |
|---|---|---|
| `image-025` | yes | `Gate::check_image` and `Metrics::measure_image` for `image` 0.25 |

Without it the crate has no dependencies and works on raw brightness buffers.
The version is part of the feature name so that a new `image` release can be
supported without breaking this crate's 1.x API.

## Minimum supported Rust version

Rust 1.88.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/photo-gate/discussions) for questions.

## License

[photo-gate](https://github.com/fernandodilland/photo-gate) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
