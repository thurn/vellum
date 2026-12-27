//! The scan of a split card, which prints two halves, made to show one half upright, as the stack
//! and the chooser of ways to cast the card show it (MTG Arena, `0f6xcsv1cA8` 16:27 to 16:34), and
//! a card whose halves both lie on their side drawn from two of Vellum's frames where the scan is
//! missing.
//!
//! A half on its side has a card's shape, so it is cut from the scan. The upright half of a card
//! with aftermath is wider than it is high, and the half with aftermath is narrower than a card,
//! so each of those is Vellum's frame around that half's art.

use kit_base::atlas::FaceSize;

use super::inset::{sample, share};
use super::layout::Geometry;
use super::{frame, geometry};
use crate::encode::dimensions;
use crate::faces::{MatchFace, SplitFace, SplitHalf, SplitPrint};

/// Where a scan prints the half with the left door, as shares of the card's width (left, right)
/// and height (top, bottom), and where it prints the right one. Measured on Grand Entryway //
/// Elegant Rotunda (DSK 15).
const HALVES: [[f32; 4]; 2] = [[0.036, 0.966, 0.484, 0.927], [0.036, 0.966, 0.029, 0.471]];

/// How much of the height of the scan an upright half takes across, with the black border on
/// both sides that gives it a card's shape.
const ACROSS: f32 = 0.479;

/// The black of a card's border.
const BORDER: [u8; 3] = [0x0c, 0x0b, 0x0b];

/// Where the scan of a card with aftermath shows the art of its upright half, as shares of the
/// card's width (left, right) and height (top, bottom), and that of the half with aftermath, whose
/// top is at its right. Measured on Cut // Ribbons (AKH 223).
const AFTERMATH_ART: [[f32; 4]; 2] = [[0.081, 0.918, 0.116, 0.331], [0.554, 0.832, 0.567, 0.909]];

/// The half of the scan `scan`, decoded at full size, that `face` shows (`SplitFace::Half`),
/// upright at `size`. The text of a half on its side runs up the scan, so its left edge is the
/// scan's lower one and its top edge the scan's left one.
#[must_use]
pub fn half_over(scan: &[u8], face: &MatchFace, size: FaceSize) -> Vec<u8> {
    let Some(SplitFace::Half { print, right }) = face.split else {
        return frame(face, size);
    };
    if print == SplitPrint::Aftermath {
        return aftermath_over(scan, face, right, size);
    }
    let [from_x, to_x, from_y, to_y] = HALVES[usize::from(right)];
    let full = whole_pixels(FaceSize::Full);
    let (width, height) = whole_pixels(size);
    if scan.len() != full.0 * full.1 * 4 {
        return frame(face, size);
    }
    let mut upright = Vec::with_capacity(width * height * 4);
    for row in 0..height {
        let x = from_x + (to_x - from_x) * share(row, 0, height);
        for column in 0..width {
            let y = f32::midpoint(from_y, to_y) + ACROSS * (0.5 - share(column, 0, width));
            let [r, g, b] = if (from_y..to_y).contains(&y) {
                sample(scan, full, (x * full.0 as f32, y * full.1 as f32))
            } else {
                BORDER
            };
            upright.extend([r, g, b, u8::MAX]);
        }
    }
    upright
}

/// Vellum's frame of `face`, one half of a card with aftermath, around that half's art on `scan`:
/// as much of the middle of it as has the shape of the frame's art box.
fn aftermath_over(scan: &[u8], face: &MatchFace, right: bool, size: FaceSize) -> Vec<u8> {
    let mut drawn = frame(face, size);
    let full = whole_pixels(FaceSize::Full);
    let (width, height) = whole_pixels(size);
    if scan.len() != full.0 * full.1 * 4 {
        return drawn;
    }
    let [from_x, to_x, from_y, to_y] = AFTERMATH_ART[usize::from(right)];
    let (from_x, to_x) = (from_x * full.0 as f32, to_x * full.0 as f32);
    let (from_y, to_y) = (from_y * full.1 as f32, to_y * full.1 as f32);
    let middle = (f32::midpoint(from_x, to_x), f32::midpoint(from_y, to_y));
    let (wide, high) = if right {
        (to_y - from_y, to_x - from_x)
    } else {
        (to_x - from_x, to_y - from_y)
    };
    let Geometry { art, .. } = geometry(face, size);
    let scale = (wide / art.width).min(high / art.height);
    let edge = |at: f32, limit: usize| (at.round().max(0.0) as usize).min(limit);
    let (left, end) = (edge(art.x, width), edge(art.right(), width));
    let (top, bottom) = (edge(art.y, height), edge(art.bottom(), height));
    for y in top..bottom {
        let down = (share(y, top, bottom) - 0.5) * art.height * scale;
        for x in left..end {
            let across = (share(x, left, end) - 0.5) * art.width * scale;
            let from = if right {
                (middle.0 - down, middle.1 + across)
            } else {
                (middle.0 + across, middle.1 + down)
            };
            let at = (y * width + x) * 4;
            drawn[at..at + 3].copy_from_slice(&sample(scan, full, from));
        }
    }
    drawn
}

/// The whole card with these `halves` on their side, the left one first, drawn at `size` as the scan
/// prints it: each half Vellum's full frame lying on its side, with its name, cost and rules.
pub(super) fn whole_sideways(halves: &[SplitHalf; 2], size: FaceSize) -> Vec<u8> {
    /// Points averaged along each side of a pixel, since a half is drawn larger than it is shown.
    const POINTS: usize = 2;
    let full = whole_pixels(FaceSize::Full);
    let (width, height) = whole_pixels(size);
    let mut pixels = [0x1a, 0x19, 0x18, u8::MAX].repeat(width * height);
    for (half, [from_x, to_x, from_y, to_y]) in halves.iter().zip(HALVES) {
        let face = MatchFace::from_image(
            "",
            half.name.clone(),
            half.colors.clone(),
            half.text.clone(),
            None,
            None,
        );
        let drawn = frame(&face, FaceSize::Full);
        for row in 0..height {
            for column in 0..width {
                let mut sum = [0_u32; 3];
                let mut inside = true;
                for point in 0..POINTS * POINTS {
                    let x = share(column * POINTS + point % POINTS, 0, width * POINTS);
                    let y = share(row * POINTS + point / POINTS, 0, height * POINTS);
                    let down = (x - from_x) / (to_x - from_x);
                    let across = (to_y - y) / (to_y - from_y);
                    if !(0.0..1.0).contains(&down) || !(0.0..1.0).contains(&across) {
                        inside = false;
                        break;
                    }
                    let at = (across * full.0 as f32, down * full.1 as f32);
                    for (sum, channel) in sum.iter_mut().zip(sample(&drawn, full, at)) {
                        *sum += u32::from(channel);
                    }
                }
                if inside {
                    let at = (row * width + column) * 4;
                    let average = sum.map(|sum| (sum / (POINTS * POINTS) as u32) as u8);
                    pixels[at..at + 3].copy_from_slice(&average);
                }
            }
        }
    }
    pixels
}

fn whole_pixels(size: FaceSize) -> (usize, usize) {
    let (width, height) = dimensions(size);
    (width as usize, height as usize)
}
