# photo-gate

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![crates.io downloads](https://img.shields.io/crates/d/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![docs.rs](https://img.shields.io/docsrs/photo-gate?style=social&logo=docsdotrs)](https://docs.rs/photo-gate)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/photo-gate/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/photo-gate/actions/workflows/ci.yml)

Distingue las fotos borrosas, oscuras, deslavadas, diminutas o demasiado
comprimidas de las que sí sirven, sin un modelo ni una imagen de referencia.

Úsala en un formulario de carga para pedir una mejor foto mientras la persona
todavía tiene la cámara en la mano.

## Uso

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

O pruébala con tus propios archivos:

```sh
cargo run --release --example check -- *.jpg
```

## Revisiones y límites predeterminados

| Problema | Métrica | Límite |
|---|---|---|
| Demasiado pequeña | lado más corto en pixeles | al menos 480 |
| Borrosa | efecto de desenfoque de Crété, de 0 (nítida) a 1 | como máximo 0.6 |
| Subexpuesta | brillo superado por el 1% de los pixeles | al menos 80 |
| Sobreexpuesta | brillo no alcanzado por el 1% de los pixeles | como máximo 175 |
| Bajo contraste | diferencia entre esos dos | al menos 40 |
| Con bloques | saltos entre bloques de 8x8 contra saltos dentro de ellos | como máximo 1.8 |

Todos los límites se pueden cambiar. `Metrics` se puede guardar y volver a evaluar
después con otros límites.

## Cómo se eligieron los límites

Se fijaron alterando seis fotos de
[scikit-image](https://github.com/scikit-image/scikit-image/tree/v0.24.0/skimage/data)
(`astronaut`, `camera`, `chelsea`, `coffee`, `motorcycle_left` y `rocket`, de
entre 451 y 741 pixeles de ancho). Los rangos abarcan las seis fotos:

| Foto | Desenfoque | | Foto | Efecto de bloques |
|---|---|---|---|---|
| Original | 0.18 – 0.35 | | JPEG calidad 90 | 1.05 – 1.13 |
| Desenfoque gaussiano, σ = 1 | 0.32 – 0.53 | | JPEG calidad 50 | 1.31 – 1.71 |
| Desenfoque gaussiano, σ = 2 | 0.57 – 0.71 | | JPEG calidad 20 | 1.66 – 2.47 |
| Desenfoque gaussiano, σ = 3 | 0.69 – 0.80 | | JPEG calidad 10 | 2.14 – 3.63 |

Es una muestra pequeña. Si tienes fotos que ya aceptaste y rechazaste, mídelas y
fija tus propios límites.

## Limitaciones

- **El ruido oculta el desenfoque.** Con σ = 3 y un ruido leve, el desenfoque bajó
  a 0.19 – 0.45 y las fotos pasaron.
- **Las fotos ampliadas no se detectan de forma confiable.** A cuatro veces su
  tamaño, el desenfoque fue de apenas 0.24 – 0.56.
- **Un efecto intencional puede parecer un defecto**, como la niebla, o un
  producto blanco sobre fondo blanco. Para este último caso, sube `max_shadows`.
- **El efecto de bloques necesita el archivo original.** Al redimensionar o
  recortar se desplaza la cuadrícula.

## Opciones

| Opción | Predeterminada | Agrega |
|---|---|---|
| `image-025` | sí | `Gate::check_image` y `Metrics::measure_image` para `image` 0.25 |

Sin ella, la biblioteca no tiene dependencias y trabaja con búferes de brillo sin
procesar. La versión forma parte del nombre de la opción para poder soportar una
nueva versión de `image` sin romper la API 1.x de esta biblioteca.

## Versión mínima de Rust

Rust 1.88.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero
lee [CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/photo-gate/discussions) para las preguntas.

## Licencia

[photo-gate](https://github.com/fernandodilland/photo-gate) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
