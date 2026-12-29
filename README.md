# mpeg7

Version 0.1.0

Rust implementation of the MPEG-7 Video Signature fine descriptor using FFmpeg conventions.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| FFmpeg 7.1.5 | **58.18%** | 1.69×–6.29× | 4/4 | 4/4 |

The reference writes XML. Rust returns signatures in memory.

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-mpeg7.git --branch main mpeg7
```

```rust
use mpeg7::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = mpeg7::hash(&[image, image], &[]).unwrap();
```

Pass 1 to 16,384 frames in display order at one frame per second, with each side between 32 and 4096 pixels. Repeat each original 8-bit Y sample in all three RGB channels in row-major order. Pass `&[]` for `thumbnails`.

The `Vec<String>` contains one descriptor per retained frame. Each string has 380 values of 0, 1 or 2 separated by two spaces. Align the sequences and minimize the mean absolute difference between corresponding values.

The algorithm measures ten groups of spatial features on a 32×32 luma grid. It drops frames with zero confidence, so a clip of flat frames yields an empty vector.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

Sizes list frame count, width and height. FFmpeg processes the same luma plane and writes XML. Rust receives three identical channels and returns the signatures in memory.

### `hash` vs. FFmpeg 7.1.5

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 4×64×64 noise | **84.10% less** | 6.29× | 175.08 | 1,101.106 |
| 5×1280×720 noise | **40.99% less** | 1.69× | 10,232.847 | 17,339.913 |
| 10×720×480 pattern | **48.30% less** | 1.93× | 8,339.4 | 16,131.648 |
| 16×317×188 pattern | **68.06% less** | 3.13× | 2,880.361 | 9,018.922 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 4×64×64 noise | 472.5 | 2442.5 | 5711.7 |
| 5×1280×720 noise | 13,488 | 25,409 | 97.72 |
| 10×720×480 pattern | 10,552 | 22,979 | 119.9 |
| 16×317×188 pattern | 4300.7 | 21,578 | 347.2 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 207.8 | 1118.4 | 1.89 | 25.88 | 1.16 | 7.20 |
| 5×1280×720 noise | 9560.3 | 17,407 | 15.13 | 32.00 | 14.41 | 23.21 |
| 10×720×480 pattern | 8409.1 | 16,517 | 11.71 | 29.84 | 10.98 | 23.21 |
| 16×317×188 pattern | 3041.8 | 11,483 | 4.68 | 26.83 | 3.95 | 11.21 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 49,152 | 8,432 | 8,432 | 89 / 0 | 29,256 | 4,648 |
| 5×1280×720 noise | 13,824,000 | 9,570 | 9,570 | 111 / 1 | 36,642 | 5,882 |
| 10×720×480 pattern | 10,368,000 | 15,548 | 15,548 | 221 / 2 | 73,284 | 11,764 |
| 16×317×188 pattern | 2,860,608 | 22,376 | 22,376 | 353 / 2 | 117,024 | 18,592 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 242.8 | 267.7 | 181.2 | 26.55 | 70.81% | 285 | 1 | 73 |
| 5×1280×720 noise | 9433.9 | 1288.4 | 9560.3 | 0 | 99.37% | 7 | 0 | 5 |
| 10×720×480 pattern | 8272.0 | 1185.7 | 8397.0 | 12.14 | 100.31% | 7 | 0 | 0 |
| 16×317×188 pattern | 2090.9 | 947.1 | 3029.5 | 12.35 | 96.17% | 17 | 0 | 34 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 1.73 | 1.89 | 1.12 | 132 | 0 |
| 5×1280×720 noise | 15.05 | 15.13 | 14.37 | 132 | 0 |
| 10×720×480 pattern | 11.56 | 11.71 | 10.94 | 132 | 0 |
| 16×317×188 pattern | 4.59 | 4.68 | 3.91 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 5×1280×720 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 10×720×480 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 16×317×188 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust maps each grid cell to its source bounds and sums contiguous runs of luma samples, avoiding division for each pixel. It selects the threshold for each feature group without fully sorting the values. Counting at least 174 nonzero quantized differences out of 348 gives the same frame selection as testing FFmpeg’s upper median for nonzero confidence.

### Lossless index storage

Five ternary values fit into one byte since 3⁵ is 243. A 380-value descriptor then occupies 76 bytes instead of 1,138 ASCII bytes, saving 93.32%. Unpack the five base-three digits before computing the mean absolute difference.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/FFmpeg/FFmpeg/blob/n7.1/libavfilter/vf_signature.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-mpeg7/blob/main/LICENSE).

The original [algorithm](src/algorithm.rs) retains its [GPL-2.0-or-later](GPL-2.txt) license and copyright notice.
