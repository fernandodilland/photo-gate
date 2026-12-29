# photo-gate

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![crates.io downloads](https://img.shields.io/crates/d/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![docs.rs](https://img.shields.io/docsrs/photo-gate?style=social&logo=docsdotrs)](https://docs.rs/photo-gate)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/photo-gate/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/photo-gate/actions/workflows/ci.yml)

Unterscheide unscharfe, dunkle, ausgewaschene, winzige oder zu stark
komprimierte Fotos von brauchbaren, ohne Modell und ohne Referenzbild.

Setze es in einem Upload-Formular ein, um nach einem besseren Foto zu fragen,
während die Person die Kamera noch in der Hand hat.

## Verwendung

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

Oder probiere es mit eigenen Dateien aus:

```sh
cargo run --release --example check -- *.jpg
```

## Prüfungen und Standardgrenzwerte

| Problem | Metrik | Grenzwert |
|---|---|---|
| Zu klein | kürzeste Seite in Pixeln | mindestens 480 |
| Unscharf | Crétés Unschärfeeffekt, von 0 (scharf) bis 1 | höchstens 0.6 |
| Unterbelichtet | Helligkeit, die 1% der Pixel überschreiten | mindestens 80 |
| Überbelichtet | Helligkeit, die 1% der Pixel nicht erreichen | höchstens 175 |
| Kontrastarm | Differenz zwischen diesen beiden | mindestens 40 |
| Blockartefakte | Sprünge zwischen 8x8-Blöcken gegenüber Sprüngen darin | höchstens 1.8 |

Jeder Grenzwert lässt sich ändern. `Metrics` können gespeichert und später mit
anderen Grenzwerten erneut bewertet werden.

## Wie die Grenzwerte gewählt wurden

Sie wurden festgelegt, indem sechs Fotos aus
[scikit-image](https://github.com/scikit-image/scikit-image/tree/v0.24.0/skimage/data)
verändert wurden (`astronaut`, `camera`, `chelsea`, `coffee`, `motorcycle_left`
und `rocket`, zwischen 451 und 741 Pixel breit). Die Bereiche gelten über die
sechs Fotos:

| Foto | Unschärfe | | Foto | Blockartefakte |
|---|---|---|---|---|
| Original | 0.18 – 0.35 | | JPEG-Qualität 90 | 1.05 – 1.13 |
| Gaußscher Weichzeichner, σ = 1 | 0.32 – 0.53 | | JPEG-Qualität 50 | 1.31 – 1.71 |
| Gaußscher Weichzeichner, σ = 2 | 0.57 – 0.71 | | JPEG-Qualität 20 | 1.66 – 2.47 |
| Gaußscher Weichzeichner, σ = 3 | 0.69 – 0.80 | | JPEG-Qualität 10 | 2.14 – 3.63 |

Das ist eine kleine Stichprobe. Wenn du Fotos hast, die du bereits akzeptiert und
abgelehnt hast, miss sie und setze deine eigenen Grenzwerte.

## Einschränkungen

- **Rauschen verdeckt Unschärfe.** Mit σ = 3 und leichtem Rauschen fiel die
  Unschärfe auf 0.19 – 0.45, und die Fotos wurden akzeptiert.
- **Vergrößerte Fotos werden nicht zuverlässig erkannt.** Bei vierfacher Größe
  betrug die Unschärfe nur 0.24 – 0.56.
- **Ein gewollter Effekt kann wie ein Fehler aussehen**, etwa Nebel oder ein
  weißes Produkt auf Weiß. Für Letzteres erhöhe `max_shadows`.
- **Die Erkennung von Blockartefakten braucht die Originaldatei.** Skalieren oder
  Zuschneiden verschiebt das Raster.

## Features

| Feature | Standard | Ergänzt |
|---|---|---|
| `image-025` | ja | `Gate::check_image` und `Metrics::measure_image` für `image` 0.25 |

Ohne dieses Feature hat das Crate keine Abhängigkeiten und arbeitet mit rohen
Helligkeitspuffern. Die Version ist Teil des Feature-Namens, damit ein neues
`image`-Release unterstützt werden kann, ohne die 1.x-API dieses Crates zu
brechen.

## Minimal unterstützte Rust-Version

Rust 1.88.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/photo-gate/discussions) für
Fragen.

## Lizenz

[photo-gate](https://github.com/fernandodilland/photo-gate) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
