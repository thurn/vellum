//! The scan of a Room, which prints its two halves lying on their side one above the other: one
//! half cut from it and turned upright, as the stack and the chooser of ways to cast the card
//! show it (MTG Arena, `0f6xcsv1cA8` 16:27 to 16:34), and the whole card drawn from two of
//! Vellum's frames where the scan is missing.

use kit_base::atlas::FaceSize;

use super::frame;
use super::inset::{sample, share};
use crate::encode::dimensions;
use crate::faces::{MatchFace, RoomFace, RoomHalf};

/// Where a scan prints the half with the left door, as shares of the card's width (left, right)
/// and height (top, bottom), and where it prints the right one. Measured on Grand Entryway //
/// Elegant Rotunda (DSK 15).
const HALVES: [[f32; 4]; 2] = [[0.036, 0.966, 0.484, 0.927], [0.036, 0.966, 0.029, 0.471]];

/// How much of the height of the scan an upright half takes across, with the black border on
/// both sides that gives it a card's shape.
const ACROSS: f32 = 0.479;

/// The black of a card's border.
const BORDER: [u8; 3] = [0x0c, 0x0b, 0x0b];

/// The half of the scan `scan`, decoded at full size, that `face` shows (`RoomFace::Half`),
/// upright at `size`. Its text runs up the scan, so its left edge is the scan's lower one and its
/// top edge the scan's left one.
#[must_use]
pub fn door_over(scan: &[u8], face: &MatchFace, size: FaceSize) -> Vec<u8> {
    let right = matches!(face.room, Some(RoomFace::Half { right: true }));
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

/// The whole card of a Room with these `halves`, the left one first, drawn at `size` as the scan
/// prints it: each half Vellum's full frame lying on its side, with its name, cost and rules.
pub(super) fn whole_room(halves: &[RoomHalf; 2], size: FaceSize) -> Vec<u8> {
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
