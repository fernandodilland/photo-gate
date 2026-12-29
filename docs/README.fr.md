# photo-gate

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![crates.io downloads](https://img.shields.io/crates/d/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![docs.rs](https://img.shields.io/docsrs/photo-gate?style=social&logo=docsdotrs)](https://docs.rs/photo-gate)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/photo-gate/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/photo-gate/actions/workflows/ci.yml)

Distinguez les photos floues, sombres, délavées, minuscules ou trop compressées
de celles qui sont exploitables, sans modèle ni image de référence.

Utilisez-le dans un formulaire d'envoi pour demander une meilleure photo pendant
que la personne a encore l'appareil en main.

## Utilisation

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

Ou essayez-le sur vos propres fichiers :

```sh
cargo run --release --example check -- *.jpg
```

## Vérifications et limites par défaut

| Problème | Métrique | Limite |
|---|---|---|
| Trop petite | plus petit côté en pixels | au moins 480 |
| Floue | effet de flou de Crété, de 0 (net) à 1 | au plus 0.6 |
| Sous-exposée | luminosité dépassée par 1% des pixels | au moins 80 |
| Surexposée | luminosité non atteinte par 1% des pixels | au plus 175 |
| Faible contraste | différence entre ces deux valeurs | au moins 40 |
| Effet de blocs | sauts entre blocs 8x8 rapportés aux sauts à l'intérieur de ceux-ci | au plus 1.8 |

Chaque limite peut être modifiée. Les `Metrics` peuvent être stockées puis
évaluées à nouveau plus tard avec d'autres limites.

## Comment les limites ont été choisies

Elles ont été fixées en altérant six photos de
[scikit-image](https://github.com/scikit-image/scikit-image/tree/v0.24.0/skimage/data)
(`astronaut`, `camera`, `chelsea`, `coffee`, `motorcycle_left` et `rocket`,
d'une largeur comprise entre 451 et 741 pixels). Les plages couvrent les six
photos :

| Photo | Flou | | Photo | Effet de blocs |
|---|---|---|---|---|
| Originale | 0.18 – 0.35 | | JPEG qualité 90 | 1.05 – 1.13 |
| Flou gaussien, σ = 1 | 0.32 – 0.53 | | JPEG qualité 50 | 1.31 – 1.71 |
| Flou gaussien, σ = 2 | 0.57 – 0.71 | | JPEG qualité 20 | 1.66 – 2.47 |
| Flou gaussien, σ = 3 | 0.69 – 0.80 | | JPEG qualité 10 | 2.14 – 3.63 |

C'est un petit échantillon. Si vous avez des photos que vous avez déjà acceptées
et refusées, mesurez-les et définissez vos propres limites.

## Limites

- **Le bruit masque le flou.** Avec σ = 3 et un léger bruit, le flou est tombé à
  0.19 – 0.45 et les photos ont été acceptées.
- **Les photos agrandies ne sont pas détectées de manière fiable.** À quatre fois
  la taille, le flou n'était que de 0.24 – 0.56.
- **Un effet voulu peut ressembler à un défaut**, comme le brouillard, ou un
  produit blanc sur fond blanc. Augmentez `max_shadows` dans ce dernier cas.
- **La détection de l'effet de blocs nécessite le fichier d'origine.** Le
  redimensionnement ou le recadrage déplace la grille.

## Fonctionnalités

| Fonctionnalité | Par défaut | Ajoute |
|---|---|---|
| `image-025` | oui | `Gate::check_image` et `Metrics::measure_image` pour `image` 0.25 |

Sans elle, la crate n'a aucune dépendance et travaille sur des tampons de
luminosité bruts. La version fait partie du nom de la fonctionnalité afin qu'une
nouvelle version d'`image` puisse être prise en charge sans casser l'API 1.x de
cette crate.

## Version minimale de Rust prise en charge

Rust 1.88.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/photo-gate/discussions) pour vos
questions.

## Licence

[photo-gate](https://github.com/fernandodilland/photo-gate) est distribué sous la
[licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
