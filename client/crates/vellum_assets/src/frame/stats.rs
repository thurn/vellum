//! The printed power and toughness covered on the scan of a creature card that is not a creature
//! now, as Hydro-Man, Fluid Felon is not while he is a land. MTG Arena shows no power and
//! toughness on such a permanent (`6aai5sMxV1o` 5:10.5).

use kit_base::atlas::FaceSize;

use super::FRAMES_DRAWN;
use super::mode::luminance;
use super::paint::Rgb;
use crate::encode::dimensions;
use crate::faces::MatchFace;

/// Where a scan prints its power and toughness box, as shares of the card's width (left, right)
/// and height (top, bottom), with its shadow. These are the modern frame's, measured on
/// Hydro-Man, Fluid Felon (SPM) and Overlord of the Balemurk (DSK).
const SCAN_STATS: [f32; 4] = [0.765, 0.955, 0.882, 0.9505];

/// The left end of the strip beside the box whose colors continue across it.
const STRIP_LEFT: f32 = 0.6;

/// Right of this share of the width, the box covers the rules box's rounded corner and the rim.
/// The frame is symmetrical, so the card's left edge shows what belongs there.
const EDGE: f32 = 0.918;

/// Below this share of the height the scan's left edge prints the collector number, which must
/// not be mirrored, and the strip crosses the pale copyright line. The frame is black there.
const COLLECTOR: f32 = 0.93;

/// `pixels`, a decoded scan of `face` at `size`, with its printed power and toughness box
/// replaced by the frame around it, when the face hides them (`MatchFace::hides_stats`).
/// `pixels` unchanged otherwise.
#[must_use]
pub fn stats_over(mut pixels: Vec<u8>, face: &MatchFace, size: FaceSize) -> Vec<u8> {
    let (width, height) = dimensions(size);
    let (width, height) = (width as usize, height as usize);
    if !face.hides_stats() || pixels.len() != width * height * 4 {
        return pixels;
    }
    FRAMES_DRAWN.with(|drawn| drawn.set(drawn.get() + 1));
    let across = |share: f32| (share * width as f32) as usize;
    let down = |share: f32| (share * height as f32) as usize;
    let [left, right, top, bottom] = SCAN_STATS;
    let mut strip: Vec<Rgb> = Vec::with_capacity(across(left) - across(STRIP_LEFT));
    for y in down(top)..down(bottom) {
        let row = &mut pixels[y * width * 4..(y + 1) * width * 4];
        let at = |row: &[u8], x: usize| [row[x * 4], row[x * 4 + 1], row[x * 4 + 2]];
        strip.clear();
        strip.extend((across(STRIP_LEFT)..across(left)).map(|x| at(row, x)));
        // The middle color by brightness is the paper's even where a line of text crosses.
        strip.sort_by(|a, b| luminance(*a).total_cmp(&luminance(*b)));
        // On the black foot the darkest tenth is the frame's, however wide the copyright line is.
        let share = if y < down(COLLECTOR) { 2 } else { 10 };
        let paper = strip[strip.len() / share];
        for x in across(left)..across(right) {
            let color = if x >= across(EDGE) && y < down(COLLECTOR) {
                at(row, width - 1 - x)
            } else {
                paper
            };
            row[x * 4..x * 4 + 3].copy_from_slice(&color);
        }
    }
    pixels
}
