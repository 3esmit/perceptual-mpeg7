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

## Implementation notes

Rust maps each grid cell to its source bounds and sums contiguous runs of luma samples, avoiding division for each pixel. It selects the threshold for each feature group without fully sorting the values. Counting at least 174 nonzero quantized differences out of 348 gives the same frame selection as testing FFmpeg’s upper median for nonzero confidence.

### Lossless index storage

Five ternary values fit into one byte since 3⁵ is 243. A 380-value descriptor then occupies 76 bytes instead of 1,138 ASCII bytes, saving 93.32%. Unpack the five base-three digits before computing the mean absolute difference. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 4 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Sizes list frame count, width and height. FFmpeg processes the same luma plane and writes XML. Rust receives three identical channels and returns the signatures in memory.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and FFmpeg 7.1.5

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 76.37 | 175.1 | 472.5 | 1101.1 | 2442.5 | 6.289× | 5711.7 |
| 5×1280×720 noise | 4456.1 | 10,233 | 13,488 | 17,340 | 25,409 | 1.695× | 97.72 |
| 10×720×480 pattern | 3575.2 | 8339.4 | 10,552 | 16,132 | 22,979 | 1.934× | 119.9 |
| 16×317×188 pattern | 1213.1 | 2880.4 | 4300.7 | 9018.9 | 21,578 | 3.131× | 347.2 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4×64×64 noise | 207.8 | 1118.4 | 1.89 | 25.88 | 1.16 | 7.20 |
| 5×1280×720 noise | 9560.3 | 17,407 | 15.13 | 32.00 | 14.41 | 23.21 |
| 10×720×480 pattern | 8409.1 | 16,517 | 11.71 | 29.84 | 10.98 | 23.21 |
| 16×317×188 pattern | 3041.8 | 11,483 | 4.68 | 26.83 | 3.95 | 11.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| 10×720×480 | FFmpeg 4.2.2 CLI | 12,055 | 12,935 | same output, includes startup |
| 10×720×480 | FFmpeg 7.1.5 CLI | 85,601 | 93,783 | same output, includes startup |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/FFmpeg/FFmpeg/blob/n7.1/libavfilter/vf_signature.c>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-mpeg7/blob/c4d01c07280cf8d885d5ed2bb58706197d304ec9/LICENSE).

The original [algorithm](src/algorithm.rs) retains its [GPL-2.0-or-later](GPL-2.txt) license and copyright notice.
