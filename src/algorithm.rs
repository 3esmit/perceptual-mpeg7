// SPDX-License-Identifier: GPL-2.0-or-later
//! MPEG-7 Video Signature, fine descriptor only. Geometry and fixed-point
//! conventions follow FFmpeg's signature.h and vf_signature.c
//! (copyright 2017 Gerion Entrup). Generate regions from the ten spatial
//! patterns rather than storing a table of individual rectangles.

use crate::Rgb;
use std::num::Wrapping;

/// Frames have already been sampled at 1 Hz, with the original Y plane
/// replicated in RGB channels. Keep only frames with nonzero confidence.
pub fn hash(frames: &[Rgb<'_>]) -> Vec<String> {
    frames.iter().filter_map(signature).collect()
}

// The summed-area table and region sums use FFmpeg's unsigned 64-bit
// arithmetic. Prefix sums can wrap even though a small rectangle fits.
type Sum = Wrapping<u64>;

struct Grid {
    prefix: [[Sum; 33]; 33],
    unit: i64,
}

impl Grid {
    fn new(frame: &Rgb<'_>) -> Self {
        const LCM: u64 = 476_985_600;
        let (width, height) = (frame.width, frame.height);
        let (w, h) = ((width / 32) as u64, (height / 32) as u64);
        let rounded = w * (w + 1) * (h * h + 1) > i64::MAX as u64 / (LCM * 255);
        let dimension = |n: usize| {
            let d = (n / 32) as u64;
            if n.is_multiple_of(32) {
                d
            } else {
                d * (d + 1)
            }
        };
        let denominator = dimension(width) * dimension(height);
        let (scale, divisor) = if rounded {
            (65536, denominator)
        } else {
            (LCM, 1)
        };
        let mut prefix = [[Wrapping(0); 33]; 33];
        // A sample at x maps to floor(32*x/width). Use the inverse
        // boundaries to sum contiguous runs without a division per pixel.
        let edge = |i: usize, n: usize| (i * n).div_ceil(32);
        for y in 0..32 {
            let top = edge(y, height);
            let bottom = edge(y + 1, height);
            let mut row = Wrapping(0);
            for x in 0..32 {
                let left = edge(x, width);
                let right = edge(x + 1, width);
                let mut sum = 0u64;
                for j in top..bottom {
                    let start = (j * width + left) * 3;
                    let end = (j * width + right) * 3;
                    sum += frame.pixels[start..end]
                        .chunks_exact(3)
                        .map(|p| p[0] as u64)
                        .sum::<u64>();
                }
                let area = (bottom - top) * (right - left);
                row += Wrapping(sum * (denominator / area as u64) * scale / divisor);
                prefix[y + 1][x + 1] = prefix[y][x + 1] + row;
            }
        }
        Self {
            prefix,
            unit: (scale * denominator / divisor) as i64,
        }
    }

    fn sum(&self, x: usize, y: usize, w: usize, h: usize) -> Sum {
        let p = &self.prefix;
        p[y + h][x + w] + p[y][x] - p[y + h][x] - p[y][x + w]
    }

    fn split(&self, x: usize, y: usize, size: usize, horizontal: bool) -> i64 {
        let (w, h) = if horizontal {
            (size, size / 2)
        } else {
            (size / 2, size)
        };
        let a = self.sum(x, y, w, h);
        let b = self.sum(x + size - w, y + size - h, w, h);
        mean(a, w * h) - mean(b, w * h)
    }

    fn ring(&self, x: usize, y: usize, size: usize, pad: usize) -> i64 {
        let side = size - 2 * pad;
        let inner = self.sum(x + pad, y + pad, side, side);
        let outer = self.sum(x, y, size, size) - inner;
        mean(outer, size * size - side * side) - mean(inner, side * side)
    }
}

fn mean(sum: Sum, area: usize) -> i64 {
    (sum.0 / area as u64) as i64
}

fn lattice(n: usize, start: usize, stride: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..n * n).map(move |i| (start + i % n * stride, start + i / n * stride))
}

fn signature(frame: &Rgb<'_>) -> Option<String> {
    if frame.width < 32 || frame.height < 32 {
        return None;
    }
    let g = Grid::new(frame);
    let square = |x, y, n| g.sum(x, y, n, n);
    let [mut a1, mut a2, mut d1, mut d2, mut d3, mut d4, mut d5, mut d6, mut d7, mut d8] =
        [20, 12, 116, 25, 36, 30, 62, 9, 50, 20].map(Vec::with_capacity);

    // A1 and D8 share quadrant order. D1 rotates the four signed
    // edge measurements in each 8x8 tile according to its location.
    for (x, y) in lattice(2, 0, 16) {
        for (u, v) in lattice(2, 0, 8) {
            a1.push(mean(square(x + u, y + v, 8), 64) - 128 * g.unit);
            d8.push(g.split(x + u, y + v, 8, (x == y) == (u == v)));
        }
    }
    for (x, y) in lattice(2, 0, 16) {
        a1.push(mean(square(x, y, 16), 256) - 128 * g.unit);
        d8.push(g.split(x, y, 16, x != y));
        for (u, v) in lattice(2, 0, 8) {
            edges(
                &g,
                &mut d1,
                x + u,
                y + v,
                if x == y {
                    [1, 2, -2, -1]
                } else {
                    [2, -1, 1, -2]
                },
            );
        }
    }
    for (x, y) in lattice(3, 2, 10) {
        a2.push(mean(square(x, y, 8), 64) - 128 * g.unit);
        edges(
            &g,
            &mut d1,
            x,
            y,
            if (x, y) == (12, 12) {
                [2, 2, -2, -2]
            } else {
                [1, 2, -2, -1]
            },
        );
    }
    for x in [9, 6, 3] {
        let n = 32 - 2 * x;
        a2.push(mean(square(x, x, n), n * n) - 128 * g.unit);
    }
    for (x, y) in lattice(2, 7, 10) {
        edges(&g, &mut d1, x, y, [2, 1, 1, 2]);
    }
    // D2 checkerboards, D3 all pairs of nine cells, D4 selected pairs
    // of the 5x5 grid (indices are row-major).
    for (x, y) in lattice(4, 0, 8).chain(lattice(3, 4, 8)) {
        d2.push(
            mean(square(x, y, 4) + square(x + 4, y + 4, 4), 32)
                - mean(square(x + 4, y, 4) + square(x, y + 4, 4), 32),
        );
    }
    let cells: Vec<_> = lattice(3, 1, 10)
        .map(|(x, y)| mean(square(x, y, 10), 100))
        .collect();
    for (i, a) in cells.iter().enumerate() {
        for b in &cells[i + 1..] {
            d3.push(a - b);
        }
    }
    let cell = |i: usize| mean(square(1 + 6 * (i % 5), 1 + 6 * (i / 5), 6), 36);
    for (i, j) in [
        (11, 13),
        (7, 17),
        (6, 18),
        (8, 16),
        (7, 13),
        (13, 17),
        (17, 11),
        (11, 7),
        (6, 8),
        (8, 18),
        (18, 16),
        (16, 6),
        (12, 2),
        (12, 14),
        (12, 22),
        (12, 10),
        (2, 22),
        (10, 14),
        (1, 3),
        (21, 23),
        (5, 15),
        (9, 19),
        (1, 5),
        (3, 9),
        (19, 23),
        (15, 21),
        (0, 4),
        (4, 24),
        (24, 20),
        (20, 0),
    ] {
        d4.push(cell(i) - cell(j));
    }
    // D5 concentric regions, D6 perpendicular rectangles and D7
    // horizontal/vertical three-cell contrasts.
    for (x, y) in lattice(3, 1, 10)
        .chain(lattice(2, 6, 10))
        .chain(lattice(5, 1, 5).filter(|&(x, y)| x % 10 != y % 10))
    {
        d5.push(g.ring(x, y, 10, 3));
    }
    for (x, y) in lattice(4, 2, 5) {
        d5.push(g.ring(x, y, 13, 5));
    }
    for (x, y) in lattice(5, 3, 5) {
        if !([3, 23].contains(&x) && [3, 23].contains(&y)) {
            d5.push(g.ring(x, y, 6, 2));
        }
    }
    for (x, y) in lattice(3, 3, 8) {
        d6.push(mean(g.sum(x, y + 2, 10, 6), 60) - mean(g.sum(x + 2, y, 6, 10), 60));
    }
    for (x, y) in lattice(5, 0, 5) {
        let center = mean(square(x + 4, y + 4, 4), 16);
        d7.push(mean(square(x, y + 4, 4) + square(x + 8, y + 4, 4), 32) - center);
        d7.push(mean(square(x + 4, y, 4) + square(x + 4, y + 8, 4), 32) - center);
    }

    let categories = [a1, a2, d1, d2, d3, d4, d5, d6, d7, d8];
    // Confidence is the upper median of the 348 quantized differences.
    // Only its zero/nonzero status is used by the fingerprint format.
    let positive = categories[2..]
        .iter()
        .flatten()
        .filter(|v| v.abs() >= g.unit / 8)
        .count();
    if positive < 174 {
        return None;
    }
    let mut output = String::with_capacity(380 * 3 - 2);
    for values in categories {
        let mut magnitudes: Vec<_> = values.iter().map(|v| v.abs()).collect();
        let threshold = *magnitudes.select_nth_unstable(values.len() * 333 / 1000).1;
        for value in values {
            if !output.is_empty() {
                output.push_str("  ");
            }
            output.push(if value < -threshold {
                '0'
            } else if value > threshold {
                '2'
            } else {
                '1'
            });
        }
    }
    Some(output)
}

// ±1 compares left/right, ±2 compares top/bottom.
fn edges(g: &Grid, out: &mut Vec<i64>, x: usize, y: usize, axes: [i64; 4]) {
    for ((u, v), axis) in lattice(2, 0, 4).zip(axes) {
        out.push(axis.signum() * g.split(x + u, y + v, 4, axis.abs() == 2));
    }
}

#[test]
fn matches_ffmpeg_xml_and_drops_zero_confidence() {
    let pixels: Vec<u8> = (0..59)
        .flat_map(|y| (0..73).flat_map(move |x| [(x * 73 + y * 27 + x * y * 19) as u8; 3]))
        .collect();
    let frame = Rgb {
        width: 73,
        height: 59,
        pixels: &pixels,
    };
    let flat = Rgb {
        width: 32,
        height: 32,
        pixels: &[128; 32 * 32 * 3],
    };
    let expected = concat!(
        "1200020202011200111100200211001102122101021221201101120011021020011201012220",
        "2111001110000202021222221221201120020012021210211012222011100010120002010122",
        "0100122021110102201212122022201201112202221011100002221112000010210122122102",
        "1122021121022101122122000222000222120011222201021111011212022011110010221221",
        "1212222200222211111212220010111010122200220121221212121222220021221120201111"
    );
    assert_eq!(
        hash(&[flat, frame]),
        [expected
            .chars()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join("  ")]
    );
}
