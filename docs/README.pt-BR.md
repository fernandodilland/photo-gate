# photo-gate

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![crates.io downloads](https://img.shields.io/crates/d/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![docs.rs](https://img.shields.io/docsrs/photo-gate?style=social&logo=docsdotrs)](https://docs.rs/photo-gate)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/photo-gate/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/photo-gate/actions/workflows/ci.yml)

Diferencie fotos borradas, escuras, desbotadas, minúsculas ou comprimidas demais
das que podem ser usadas, sem um modelo nem uma imagem de referência.

Use-o em um formulário de upload para pedir uma foto melhor enquanto a pessoa
ainda está com a câmera na mão.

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

Ou experimente em arquivos seus:

```sh
cargo run --release --example check -- *.jpg
```

## Verificações e limites padrão

| Problema | Métrica | Limite |
|---|---|---|
| Pequena demais | menor lado em pixels | pelo menos 480 |
| Borrada | efeito de desfoque de Crété, de 0 (nítida) a 1 | no máximo 0.6 |
| Subexposta | brilho superado por 1% dos pixels | pelo menos 80 |
| Superexposta | brilho não alcançado por 1% dos pixels | no máximo 175 |
| Baixo contraste | diferença entre esses dois | pelo menos 40 |
| Com blocos | degraus entre blocos 8x8 em relação aos degraus dentro deles | no máximo 1.8 |

Todos os limites podem ser alterados. `Metrics` pode ser armazenado e avaliado
novamente mais tarde com outros limites.

## Como os limites foram escolhidos

Eles foram definidos alterando seis fotos do
[scikit-image](https://github.com/scikit-image/scikit-image/tree/v0.24.0/skimage/data)
(`astronaut`, `camera`, `chelsea`, `coffee`, `motorcycle_left` e `rocket`, com
largura entre 451 e 741 pixels). Os intervalos abrangem as seis fotos:

| Foto | Desfoque | | Foto | Efeito de blocos |
|---|---|---|---|---|
| Original | 0.18 – 0.35 | | JPEG qualidade 90 | 1.05 – 1.13 |
| Desfoque gaussiano, σ = 1 | 0.32 – 0.53 | | JPEG qualidade 50 | 1.31 – 1.71 |
| Desfoque gaussiano, σ = 2 | 0.57 – 0.71 | | JPEG qualidade 20 | 1.66 – 2.47 |
| Desfoque gaussiano, σ = 3 | 0.69 – 0.80 | | JPEG qualidade 10 | 2.14 – 3.63 |

É uma amostra pequena. Se você tiver fotos que já aceitou e rejeitou, meça-as e
defina seus próprios limites.

## Limitações

- **O ruído esconde o desfoque.** Com σ = 3 e um ruído leve, o desfoque caiu
  para 0.19 – 0.45 e as fotos passaram.
- **Fotos ampliadas não são detectadas de forma confiável.** Com quatro vezes o
  tamanho, o desfoque foi de apenas 0.24 – 0.56.
- **Um efeito proposital pode parecer um defeito**, como neblina ou um produto
  branco sobre fundo branco. Aumente `max_shadows` neste último caso.
- **O efeito de blocos precisa do arquivo original.** Redimensionar ou recortar
  desloca a grade.

## Features

| Feature | Padrão | O que adiciona |
|---|---|---|
| `image-025` | sim | `Gate::check_image` e `Metrics::measure_image` para `image` 0.25 |

Sem ela, o crate não tem dependências e trabalha com buffers de brilho brutos.
A versão faz parte do nome da feature para que uma nova versão do `image` possa
ser suportada sem quebrar a API 1.x deste crate.

## Versão mínima de Rust suportada

Rust 1.88.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/photo-gate/discussions) para
perguntas.

## Licença

O [photo-gate](https://github.com/fernandodilland/photo-gate) é distribuído sob
a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
