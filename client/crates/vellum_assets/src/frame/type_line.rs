//! Words drawn over a scan's printed ones, in the color of the bar they lie on: a permanent's
//! current type line, for a card whose types an effect changed, as a copy of Stitcher's Supplier
//! made by Mockingbird is a Zombie Bird, and the title of an ability that has one of its own, as
//! earthbend's return is titled "Earthbend" over its land's picture. So is the name a copy keeps
//! for itself, as Superior Spider-Man does whatever he copies.

use kit_base::atlas::FaceSize;
use kit_text::text::fonts::Font;
use tiny_skia::{Pixmap, Shader};

use super::layout::{Box2, Geometry, TextStyle};
use super::mode::{LIGHT_INK, luminance, paper};
use super::paint::{Canvas, color};
use super::{FRAMES_DRAWN, INK, with_typesetter};
use crate::encode::dimensions;
use crate::faces::MatchFace;

/// Where a scan prints its type line, as shares of the card's width (left, right) and height
/// (top, bottom): the type bar's inside from its rounded left end to just before the set
/// symbol, which stays visible. These are the modern frame's, measured on Stitcher's Supplier
/// (M19). An older frame's bar lies a little lower, and the cover still hides most of its words.
const SCAN_TYPE: [f32; 4] = [0.07, 0.82, 0.568, 0.611];

/// Where a scan prints its name, in the same shares: the title bar's inside, from its rounded left
/// end to its right end. A basic land prints no cost there.
const SCAN_TITLE: [f32; 4] = [0.07, 0.93, 0.05, 0.093];

/// How wide a scan prints one symbol of a mana cost, as a share of the card's width.
const SCAN_SYMBOL: f32 = 0.055;

/// `pixels`, a decoded scan of `face` at `size`, with its type bar's words covered in the bar's
/// own color and the face's current type line (`FaceText::type_line`) printed there, when an
/// effect changed it (`MatchFace::printed_type_line`). The rest of the scan stays as printed.
/// `pixels` unchanged when the type line is the printed one.
#[must_use]
pub fn type_line_over(pixels: Vec<u8>, face: &MatchFace, size: FaceSize) -> Vec<u8> {
    if face.printed_type_line.is_none() {
        return pixels;
    }
    words_over(pixels, &face.text.type_line, SCAN_TYPE, 0.048, size)
}

/// `pixels`, a decoded scan of `face` at `size`, with the title of its plate (`Plate::title`) or
/// the name a copy's exception gives it (`MatchFace::title`) printed over the card's name.
/// `pixels` unchanged when it has neither.
#[must_use]
pub fn title_over(pixels: Vec<u8>, face: &MatchFace, size: FaceSize) -> Vec<u8> {
    if let Some(title) = face.plate.as_ref().and_then(|plate| plate.title.as_deref()) {
        return words_over(pixels, title, SCAN_TITLE, 0.053, size);
    }
    let Some(name) = face.title.as_deref() else {
        return pixels;
    };
    // The name stops short of the mana cost printed at the bar's right end.
    let cost = face.text.mana_cost.as_deref().unwrap_or_default();
    let symbols = u8::try_from(cost.matches('{').count()).unwrap_or(u8::MAX);
    let [left, right, top, bottom] = SCAN_TITLE;
    let area = [
        left,
        (right - SCAN_SYMBOL * f32::from(symbols)).max(0.5),
        top,
        bottom,
    ];
    words_over(pixels, name, area, 0.053, size)
}

/// `pixels`, a decoded scan at `size`, with the bar at `area` (shares as [`SCAN_TYPE`]'s) covered
/// in its own color and `words` printed there, at most `height` of the card's width tall.
fn words_over(
    pixels: Vec<u8>,
    words: &str,
    area: [f32; 4],
    height: f32,
    size: FaceSize,
) -> Vec<u8> {
    let (width, tall) = dimensions(size);
    let Some(size_of) = tiny_skia::IntSize::from_wh(width, tall) else {
        return pixels;
    };
    // A decoded scan is opaque, so its pixels are already premultiplied.
    let Some(pixmap) = Pixmap::from_vec(pixels, size_of) else {
        return Vec::new();
    };
    FRAMES_DRAWN.with(|drawn| drawn.set(drawn.get() + 1));
    with_typesetter(|text| {
        let card = Geometry::new(size).card;
        let [left, right, top, bottom] = area;
        let bar = Box2 {
            x: card.x + left * card.width,
            y: card.y + top * card.height,
            width: (right - left) * card.width,
            height: (bottom - top) * card.height,
        };
        let paper = paper(&pixmap, bar);
        let mut canvas = Canvas::new(pixmap);
        canvas.fill_box(bar, 0.1 * bar.height, Shader::SolidColor(color(paper, 1.0)));
        let ink = if luminance(paper) > 128.0 {
            INK
        } else {
            LIGHT_INK
        };
        // The drawn frame's type line style (`draw_frame`), at the printed line's height.
        let style = TextStyle {
            font: Font::CrimsonPro,
            weight: 650.0,
            size: height * card.width,
            line_height: 1.0,
            color: ink,
        };
        let pad = 0.012 * card.width;
        let set = text.set_line_to_fit(words, style, bar.width - 2.0 * pad);
        canvas.text(&set, (bar.x + pad, bar.y + (bar.height - set.height) / 2.0));
        canvas.pixmap.take()
    })
}
