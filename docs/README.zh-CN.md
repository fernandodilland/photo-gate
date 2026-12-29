# photo-gate

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![crates.io downloads](https://img.shields.io/crates/d/photo-gate?style=social&logo=rust)](https://crates.io/crates/photo-gate)
[![docs.rs](https://img.shields.io/docsrs/photo-gate?style=social&logo=docsdotrs)](https://docs.rs/photo-gate)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/photo-gate/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/photo-gate/actions/workflows/ci.yml)

把模糊、过暗、发灰、过小或过度压缩的照片与可用的照片区分开，不需要模型，也不需要参考图像。

把它用在上传表单里，就可以趁用户手里还拿着相机时，请对方拍一张更好的照片。

## 用法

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

也可以用你自己的文件试一试：

```sh
cargo run --release --example check -- *.jpg
```

## 检查项与默认阈值

| 问题 | 指标 | 阈值 |
|---|---|---|
| 尺寸过小 | 最短边的像素数 | 至少 480 |
| 模糊 | Crété 模糊效应值，从 0（清晰）到 1 | 至多 0.6 |
| 曝光不足 | 有 1% 的像素超过的亮度 | 至少 80 |
| 曝光过度 | 有 1% 的像素达不到的亮度 | 至多 175 |
| 对比度低 | 上述两者之差 | 至少 40 |
| 块状伪影 | 8x8 块之间的跳变与块内部跳变之比 | 至多 1.8 |

每个阈值都可以修改。`Metrics` 可以保存下来，以后再用其他阈值重新判定。

## 阈值是如何选定的

这些阈值是通过对来自 [scikit-image](https://github.com/scikit-image/scikit-image/tree/v0.24.0/skimage/data) 的六张照片（`astronaut`、`camera`、`chelsea`、`coffee`、`motorcycle_left` 和 `rocket`，宽度在 451 到 741 像素之间）做改动来确定的。下面的范围覆盖这六张照片：

| 照片 | 模糊度 | | 照片 | 块状程度 |
|---|---|---|---|---|
| 原图 | 0.18 – 0.35 | | JPEG 质量 90 | 1.05 – 1.13 |
| 高斯模糊，σ = 1 | 0.32 – 0.53 | | JPEG 质量 50 | 1.31 – 1.71 |
| 高斯模糊，σ = 2 | 0.57 – 0.71 | | JPEG 质量 20 | 1.66 – 2.47 |
| 高斯模糊，σ = 3 | 0.69 – 0.80 | | JPEG 质量 10 | 2.14 – 3.63 |

这个样本很小。如果你手上有已经接受和拒绝过的照片，请对它们进行测量，并设定你自己的阈值。

## 局限

- **噪声会掩盖模糊**。在 σ = 3 并带有轻微噪声时，模糊度降到了 0.19 – 0.45，照片通过了检查。
- **放大过的照片无法可靠地检测出来**。放大到四倍尺寸时，模糊度只有 0.24 – 0.56。
- **刻意制造的效果可能看起来像缺陷**，例如雾气，或白底上的白色商品。对于后者，请调高 `max_shadows`。
- **块状伪影检测需要原始文件**。缩放或裁剪会使网格移位。

## Features

| Feature | 默认启用 | 添加的内容 |
|---|---|---|
| `image-025` | 是 | 面向 `image` 0.25 的 `Gate::check_image` 和 `Metrics::measure_image` |

不启用它时，本 crate 没有任何依赖，直接处理原始亮度缓冲区。版本号是 feature 名称的一部分，这样在支持新的 `image` 版本时，不会破坏本 crate 的 1.x API。

## 最低支持的 Rust 版本

Rust 1.88。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/photo-gate/discussions) 提问。

## 许可证

[photo-gate](https://github.com/fernandodilland/photo-gate) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
