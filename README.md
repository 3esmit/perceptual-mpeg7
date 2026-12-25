# perceptual-mpeg7

Rust implementation of the MPEG-7 Video Signature fine descriptor using FFmpeg conventions.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-mpeg7.git perceptual-mpeg7
```

```rust
use perceptual_mpeg7::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_mpeg7::hash(&[image, image], &[]).unwrap();
```

Pass 1 to 16,384 frames in display order at one frame per second, with each side between 32 and 4096 pixels. Repeat each original 8-bit Y sample in all three RGB channels in row-major order. Pass `&[]` for `thumbnails`.

The `Vec<String>` contains one descriptor per retained frame. Each string has 380 values of 0, 1 or 2 separated by two spaces. Align the sequences and minimize the mean absolute difference between corresponding values.

The algorithm measures ten groups of spatial features on a 32×32 luma grid. It drops frames with zero confidence, so a clip of flat frames yields an empty vector.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/FFmpeg/FFmpeg/blob/n7.1/libavfilter/vf_signature.c>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).

The original [algorithm](src/algorithm.rs) retains its [GPL-2.0-or-later](GPL-2.txt) license and copyright notice.
