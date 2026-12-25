//! The scan of a Case that is not solved: its "Solved —" section is dimmed where it is printed, so
//! that nothing but its ink changes as the Case is solved (MTG Arena, `VBLoMG5n7uQ` 21:13 to
//! 21:15).

use tiny_skia::{Pixmap, PremultipliedColorU8};

use super::layout::Box2;
use super::mode::{FADED, luminance, paper};
use super::paint::{Rgb, mix};
use crate::faces::MatchFace;

/// Where a Case's scan prints its rules, at the right of its art, as shares of the card's width
/// (left, right) and height (top, bottom). Measured on Case of the Crimson Pulse (MKM 114).
pub(super) const SCAN_RULES: [f32; 4] = [0.512, 0.918, 0.118, 0.838];

/// The least height of the blank paper round the line between two sections, as a share of the
/// card's height: more than the space between two lines or two paragraphs of one section.
const LEAST_GAP: f32 = 0.03;

/// The darkness that ink has and the line between two sections, which is a hair wide and fades
/// out at both ends, has not, below the paper around it (0 to 255).
const INKED: f32 = 60.0;

/// Whether `face` is a Case, whose modes are the sections that hold while it is not solved.
pub(super) fn is_case(face: &MatchFace) -> bool {
    face.mode.is_some() && face.text.type_line.split(' ').any(|word| word == "Case")
}

/// `scan`, a Case's, with its last section faded into the paper. Gives the scan back when it
/// prints no two sections apart where a Case does.
pub(super) fn dim_solved(mut scan: Pixmap) -> Result<Vec<u8>, Pixmap> {
    let (width, height) = (scan.width() as f32, scan.height() as f32);
    let [left, right, top, bottom] = SCAN_RULES;
    let Some(section) = last_section(&scan) else {
        return Err(scan);
    };
    let paper = paper(
        &scan,
        Box2 {
            x: left * width,
            y: top * height,
            width: (right - left) * width,
            height: (bottom - top) * height,
        },
    );
    let across = scan.width() as usize;
    let columns = (left * width) as usize..(right * width) as usize;
    let pixels = scan.pixels_mut();
    for y in section..(bottom * height) as usize {
        for pixel in &mut pixels[y * across..][columns.clone()] {
            let [r, g, b] = mix(rgb(*pixel), FADED, paper);
            // A decoded scan is opaque.
            *pixel = PremultipliedColorU8::from_rgba(r, g, b, u8::MAX).unwrap_or(*pixel);
        }
    }
    Ok(scan.take())
}

/// The row where the last section of a Case's `scan` begins: the end of the last band of blank
/// paper as high as the one round the line between two sections, with print under it.
fn last_section(scan: &Pixmap) -> Option<usize> {
    let (width, height) = (scan.width() as f32, scan.height() as f32);
    let [left, right, top, bottom] = SCAN_RULES;
    // Clear of the rim at the left and of the shade at the right.
    let columns = ((left + 0.035) * width) as usize..((right - 0.03) * width) as usize;
    let least = (LEAST_GAP * height) as usize;
    let across = scan.width() as usize;
    let mut row = Vec::with_capacity(columns.len());
    let (mut blank, mut section) = (0, None);
    for y in (top * height) as usize..(bottom * height) as usize {
        row.clear();
        let pixels = &scan.pixels()[y * across..][columns.clone()];
        row.extend(pixels.iter().map(|&pixel| luminance(rgb(pixel))));
        row.sort_by(f32::total_cmp);
        let (ink, paper) = (row[row.len() / 50], row[row.len() / 2]);
        if paper - ink < INKED {
            blank += 1;
            continue;
        }
        if blank >= least {
            section = Some(y);
        }
        blank = 0;
    }
    section
}

fn rgb(pixel: PremultipliedColorU8) -> Rgb {
    [pixel.red(), pixel.green(), pixel.blue()]
}
