#![doc = include_str!("../README.md")]
//! MPEG-7 Video Signature fine descriptors.
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;

/// Hash one frame per second, with the original Y plane repeated in all
/// three channels. Each side must be between 32 and 4096 pixels. Pass an
/// empty `thumbnails` slice. Only frames with nonzero confidence are returned.
///
/// Supply 1 to 16,384 frames. Invalid frame data or thumbnails return an error.
pub fn hash(frames: &[Rgb<'_>], thumbnails: &[u8]) -> Result<Vec<String>, &'static str> {
    if frames.is_empty() {
        return Err("expected at least one video frame");
    }
    if frames.len() > 16384 {
        return Err("too many video frames");
    }
    if !thumbnails.is_empty() {
        return Err("invalid keyframe thumbnails");
    }
    for frame in frames {
        if !(32..=4096).contains(&frame.width)
            || !(32..=4096).contains(&frame.height)
            || frame.pixels.len() != frame.width * frame.height * 3
        {
            return Err("invalid video frame");
        }
        if frame
            .pixels
            .chunks_exact(3)
            .any(|p| p[0] != p[1] || p[1] != p[2])
        {
            return Err("expected luma replicated in all three channels");
        }
    }
    Ok(algorithm::hash(frames))
}

#[test]
fn rejects_empty_and_malformed_frames() {
    assert_eq!(hash(&[], &[]), Err("expected at least one video frame"));
    let bad = Rgb {
        width: usize::MAX,
        height: 32,
        pixels: &[],
    };
    assert_eq!(hash(&[bad], &[]), Err("invalid video frame"));
}

#[test]
fn requires_the_y_plane_in_all_channels() {
    let mut pixels = [0; 32 * 32 * 3];
    let frame = Rgb {
        width: 32,
        height: 32,
        pixels: &pixels,
    };
    assert!(hash(&[frame], &[]).unwrap().is_empty());
    pixels[0] = 255;
    let color = Rgb {
        width: 32,
        height: 32,
        pixels: &pixels,
    };
    assert_eq!(
        hash(&[color], &[]),
        Err("expected luma replicated in all three channels")
    );
}
