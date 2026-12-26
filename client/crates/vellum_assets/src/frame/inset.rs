//! The scan of an Adventure or Omen card, which prints both of its halves, made to show one.
//!
//! MTG Arena's chooser of ways to cast such a card shows each half as a card of its own
//! (`SN9QFe2kM4Y` 42:44.0, `SsXhLYvN2gk` 43:19.2): here, Vellum's frame with that half's name,
//! cost, type line and text around the scan's art, since an Omen can have another color than its
//! creature. While the Adventure or Omen is on the stack, Arena shows the whole card with the
//! permanent's half dimmed (`SsXhLYvN2gk` 43:22.0).

use kit_base::atlas::FaceSize;

use super::frame;
use super::{geometry, layout::Geometry};
use crate::encode::dimensions;
use crate::faces::{AdventureBox, MatchFace};

/// Where a scan shows its art, as shares of the card's width (left, right) and height (top,
/// bottom). These are the modern frame's, measured on Dirgur Island Dragon (TDM).
const SCAN_ART: [f32; 4] = [0.078, 0.922, 0.114, 0.556];

/// The part of the card back that a face-down card shows as its art, in the same shares: the five
/// colored stones in the middle, in the shape of the frame's art box.
const BACK_ART: [f32; 4] = [0.118, 0.882, 0.3, 0.7];

/// Where a scan prints the two rules boxes, in the same shares.
const SCAN_ADVENTURE: [f32; 4] = [0.07, 0.5, 0.628, 0.912];
const SCAN_PERMANENT: [f32; 4] = [0.5, 0.93, 0.628, 0.912];

/// How much of the scan's light is left in the inactive half on the stack.
const DIMMED: f32 = 0.55;

/// `pixels`, a decoded scan of `face` at `size`: replaced by Vellum's frame around the scan's art
/// for a single half or a face-down card. On the stack, dim the inactive rules box.
#[must_use]
pub fn inset_over(mut pixels: Vec<u8>, face: &MatchFace, size: FaceSize) -> Vec<u8> {
    let (width, height) = dimensions(size);
    let (width, height) = (width as usize, height as usize);
    if pixels.len() != width * height * 4 {
        return pixels;
    }
    let whole = |at: f32, limit: usize| (at.round().max(0.0) as usize).min(limit);
    if !face.half {
        let [left, right, top, bottom] = match face.adventure_box() {
            Some(AdventureBox::Adventure) => SCAN_PERMANENT,
            Some(AdventureBox::PermanentSpell) => SCAN_ADVENTURE,
            _ => return pixels,
        };
        let card = geometry(face, size).card;
        let columns =
            whole(card.x + left * card.width, width)..whole(card.x + right * card.width, width);
        for y in
            whole(card.y + top * card.height, height)..whole(card.y + bottom * card.height, height)
        {
            let row = &mut pixels[(y * width + columns.start) * 4..(y * width + columns.end) * 4];
            for pixel in row.as_chunks_mut::<4>().0 {
                for channel in &mut pixel[..3] {
                    *channel = (f32::from(*channel) * DIMMED) as u8;
                }
            }
        }
        return pixels;
    }
    let Geometry { card, art, .. } = geometry(face, size);
    let mut drawn = frame(face, size);
    let [left, right, top, bottom] = if face.is_face_down() {
        BACK_ART
    } else {
        SCAN_ART
    };
    let (from_x, to_x) = (whole(art.x, width), whole(art.right(), width));
    let (from_y, to_y) = (whole(art.y, height), whole(art.bottom(), height));
    for y in from_y..to_y {
        let down = top + (bottom - top) * share(y, from_y, to_y);
        for x in from_x..to_x {
            let across = left + (right - left) * share(x, from_x, to_x);
            let color = sample(
                &pixels,
                (width, height),
                (card.x + across * card.width, card.y + down * card.height),
            );
            let at = (y * width + x) * 4;
            drawn[at..at + 3].copy_from_slice(&color);
        }
    }
    drawn
}

/// How far the middle of pixel `at` lies from `from` to `to`.
pub(super) fn share(at: usize, from: usize, to: usize) -> f32 {
    ((at - from) as f32 + 0.5) / (to - from) as f32
}

/// The color of `pixels`, `width` by `height`, at the point `(x, y)`, between the four pixels
/// around it.
pub(super) fn sample(
    pixels: &[u8],
    (width, height): (usize, usize),
    (x, y): (f32, f32),
) -> [u8; 3] {
    let (x, y) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
    let (column, row) = ((x as usize).min(width - 1), (y as usize).min(height - 1));
    let (right, below) = ((column + 1).min(width - 1), (row + 1).min(height - 1));
    let (dx, dy) = (x.fract(), y.fract());
    std::array::from_fn(|channel| {
        let at =
            |column: usize, row: usize| f32::from(pixels[(row * width + column) * 4 + channel]);
        let upper = at(column, row) * (1.0 - dx) + at(right, row) * dx;
        let lower = at(column, below) * (1.0 - dx) + at(right, below) * dx;
        (upper * (1.0 - dy) + lower * dy).round() as u8
    })
}
