# photo-gate

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![crates.io downloads](https://img.shields.io/crates/d/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![docs.rs](https://img.shields.io/docsrs/photo-gate?style=social&logo=docsdotrs)](https://docs.rs/photo-gate)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/photo-gate/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/photo-gate/actions/workflows/ci.yml)

ぼやけた写真、暗い写真、白飛びした写真、小さすぎる写真、圧縮しすぎた写真を、使える写真と区別します。モデルも参照画像も必要ありません。

アップロードフォームに組み込めば、利用者がまだカメラを手にしているうちに、より良い写真を求めることができます。

## 使い方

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

手元のファイルで試すこともできます。

```sh
cargo run --release --example check -- *.jpg
```

## 検査項目とデフォルトのしきい値

| 問題 | 指標 | しきい値 |
|---|---|---|
| 小さすぎる | 短辺のピクセル数 | 480 以上 |
| ぼやけている | Crété のぼけ指標。0 (鮮明) から 1 | 0.6 以下 |
| 露出不足 | 1% のピクセルがこれを上回る明るさ | 80 以上 |
| 露出過多 | 1% のピクセルがこれに満たない明るさ | 175 以下 |
| 低コントラスト | 上記 2 つの差 | 40 以上 |
| ブロックノイズ | 8x8 ブロック間の段差と、ブロック内の段差との比 | 1.8 以下 |

すべてのしきい値は変更できます。`Metrics` は保存しておき、後から別のしきい値で判定し直すことができます。

## しきい値の決め方

しきい値は、[scikit-image](https://github.com/scikit-image/scikit-image/tree/v0.24.0/skimage/data) の 6 枚の写真 (`astronaut`、`camera`、`chelsea`、`coffee`、`motorcycle_left`、`rocket`。幅は 451 から 741 ピクセル) を加工して設定しました。範囲は 6 枚の写真全体のものです。

| 写真 | ぼけ | | 写真 | ブロックノイズ |
|---|---|---|---|---|
| オリジナル | 0.18 – 0.35 | | JPEG 品質 90 | 1.05 – 1.13 |
| ガウシアンぼかし、σ = 1 | 0.32 – 0.53 | | JPEG 品質 50 | 1.31 – 1.71 |
| ガウシアンぼかし、σ = 2 | 0.57 – 0.71 | | JPEG 品質 20 | 1.66 – 2.47 |
| ガウシアンぼかし、σ = 3 | 0.69 – 0.80 | | JPEG 品質 10 | 2.14 – 3.63 |

これは小さなサンプルです。すでに受け付けた写真と却下した写真があれば、それらを計測して独自のしきい値を設定してください。

## 制限事項

- **ノイズはぼけを隠します。** σ = 3 に軽いノイズを加えると、ぼけの値は 0.19 – 0.45 に下がり、写真は検査を通過しました。
- **拡大された写真は確実には検出できません。** 4 倍のサイズでは、ぼけの値は 0.24 – 0.56 にとどまりました。
- **意図的な効果が欠陥のように見える場合があります。** 霧や、白い背景に置いた白い商品などです。後者の場合は `max_shadows` を引き上げてください。
- **ブロックノイズの検出には元のファイルが必要です。** リサイズや切り抜きを行うと、ブロックの格子がずれます。

## フィーチャー

| フィーチャー | デフォルト | 追加されるもの |
|---|---|---|
| `image-025` | 有効 | `image` 0.25 向けの `Gate::check_image` と `Metrics::measure_image` |

これを無効にすると、このクレートに依存クレートはなくなり、生の輝度バッファーを対象に動作します。フィーチャー名にバージョンが含まれているのは、このクレートの 1.x API を壊さずに `image` の新しいリリースに対応できるようにするためです。

## サポートする最小の Rust バージョン

Rust 1.88 です。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/photo-gate/discussions) をご利用ください。

## ライセンス

[photo-gate](https://github.com/fernandodilland/photo-gate) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
