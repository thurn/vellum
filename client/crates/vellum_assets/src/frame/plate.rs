//! The texture for one ability, drawn over its source card.

use kit_base::atlas::FaceSize;
use kit_text::text::fonts::Font;
use tiny_skia::{FillRule, Mask, Path, PathBuilder, Pixmap, Shader, Transform};

use super::layout::{Box2, Geometry, TextStyle, Typesetter};
use super::look::{Look, family, look, texture};
use super::paint::{Canvas, Rgb, color, rounded, stops, vertical};
use super::scroll::draw_scroll;
use super::{FRAMES_DRAWN, INK, with_typesetter};
use crate::encode::dimensions;
use crate::faces::{MatchFace, Plate, PlateKind};

/// `pixels`, a decoded scan of `face` at `size`, with its plate drawn over its lower half, in
/// the look of the face's frame family, or for a Saga's scroll the scroll with the scan's art
/// (`Plate::scroll`). `pixels` unchanged when the face has no plate.
#[must_use]
pub fn plate_over(pixels: Vec<u8>, face: &MatchFace, size: FaceSize) -> Vec<u8> {
    let Some(plate) = &face.plate else {
        return pixels;
    };
    FRAMES_DRAWN.with(|drawn| drawn.set(drawn.get() + 1));
    let (width, height) = dimensions(size);
    let Some(size_of) = tiny_skia::IntSize::from_wh(width, height) else {
        return pixels;
    };
    // A decoded scan is opaque, so its pixels are already premultiplied.
    let Some(pixmap) = Pixmap::from_vec(pixels, size_of) else {
        return Vec::new();
    };
    let look = look(family(&face.colors, &face.text));
    if plate.scroll {
        return draw_scroll(&pixmap, &face.text, &look, (size, true)).take();
    }
    with_typesetter(|text| {
        let mut canvas = Canvas::new(pixmap);
        draw_plate(&mut canvas, text, plate, &look, size, true);
        canvas.pixmap.take()
    })
}

/// The plate over the lower half of a face that says one ability: paper tinted like the
/// source card's frame (`look`), in a band of the frame's color inside a dark line, its label on
/// a tab across its top, and the ability's words in its middle, shrunk to fit.
pub(super) fn draw_plate(
    canvas: &mut Canvas,
    text: &mut Typesetter,
    plate: &Plate,
    look: &Look,
    size: FaceSize,
    scan: bool,
) {
    let g = Geometry::new(size);
    let card = g.card;
    let em = if plate.choice {
        card.width / 12.0
    } else {
        g.em
    };
    let curved = scan && plate.choice;
    let area = Box2 {
        x: card.x + 0.05 * card.width,
        y: card.y + 0.56 * card.height,
        width: 0.9 * card.width,
        height: (1.0 - 0.56 - if curved { 0.02 } else { 0.045 }) * card.height,
    };
    if let Some(numeral) = plate.numeral {
        draw_numeral(canvas, text, g.art, area.y, numeral);
    }
    let radius = 0.35 * em;
    let solid = |rgb: Rgb| Shader::SolidColor(color(rgb, 1.0));
    let band = area.inset(0.08 * em, 0.08 * em, 0.08 * em, 0.08 * em);
    let paper = band.inset(0.12 * em, 0.12 * em, 0.12 * em, 0.12 * em);
    let fill = vertical(
        paper,
        stops(&[(0.0, look.paper[0], 1.0), (1.0, look.paper[1], 1.0)]),
    );
    let shape = if curved {
        // The scan ends where the plate begins, inside the curved foot of the web's
        // `.stack-item-scanned`. Its printed rules box and collector line are hidden.
        clip_choice(canvas, card, area.y);
        canvas.fill(
            outline(area, [0.0; 2], area.height * 0.36).as_ref(),
            solid(look.rim),
        );
        canvas.fill(
            outline(band, [0.0; 2], band.height * 0.36).as_ref(),
            solid(look.band),
        );
        outline(paper, [0.0; 2], paper.height * 0.36)
    } else {
        canvas.fill_box(area, radius, solid(look.rim));
        canvas.fill_box(band, radius - 0.08 * em, solid(look.band));
        rounded(paper, radius - 0.2 * em)
    };
    canvas.fill(shape.as_ref(), fill);
    if let Some(shape) = &shape {
        texture(canvas, shape, look, em);
    }
    if !curved {
        canvas.edge_inside(paper, radius - 0.2 * em, 0.1 * em, color(look.edge, 0.45));
    }
    let top = if curved { band.y } else { area.y };
    let label = match plate.kind {
        PlateKind::Triggered => "TRIGGERED ABILITY",
        PlateKind::Action => "ABILITY",
        PlateKind::Activated => "ACTIVATED ABILITY",
    };
    let below_tab = draw_tab(canvas, text, area, (top, em), (label, look.tab), curved);
    // On a scanned choice, leave more room at the bottom for the curved plate.
    let size = f32::from(plate.rules_size) / 100.0 * em;
    let rules_area = if curved { band } else { area };
    let mut room = Box2 {
        y: below_tab,
        height: rules_area.bottom() - below_tab,
        ..rules_area
    }
    .inset(
        0.3 * size,
        if curved { 0.9 } else { 0.55 } * size,
        if curved { 1.7 } else { 0.3 } * size,
        if curved { 0.9 } else { 0.55 } * size,
    );
    let mut rules = plate.rules.as_str();
    if let Some((cost, effect)) = plate.loyalty() {
        let badge = draw_cost(canvas, text, area, cost);
        room.height = badge.y - room.y - 0.15 * size;
        rules = effect;
    }
    let style = TextStyle {
        font: Font::CrimsonPro,
        weight: 560.0,
        size,
        line_height: 1.22,
        color: INK,
    };
    let set = text.set_block_to_fit(rules, style, (room.width, room.height), plate.choice);
    let top = room.y + ((room.height - set.height) / 2.0).max(0.0);
    canvas.text(&set, (room.x, top));
}

/// Arena puts the loyalty cost at the foot of the ability, where it stays legible
/// even when the effect needs smaller type (`LnC4VDdzG6E` at 49:51).
fn draw_cost(canvas: &mut Canvas, text: &mut Typesetter, area: Box2, cost: &str) -> Box2 {
    let height = area.width * 0.15;
    let number = text.set(
        cost,
        TextStyle {
            font: Font::CrimsonPro,
            weight: 700.0,
            size: height * 0.86,
            line_height: 1.0,
            color: [0xff, 0xfa, 0xef],
        },
        None,
        false,
    );
    let width = (number.width + 0.6 * height).max(1.6 * height);
    let badge = Box2 {
        x: area.x + (area.width - width) / 2.0,
        y: area.bottom() - 1.12 * height,
        width,
        height,
    };
    canvas.fill_box(badge, 0.32 * height, Shader::SolidColor(color(INK, 1.0)));
    let x = badge.x + (width - number.width) / 2.0;
    let y = badge.y + (height - number.height) / 2.0;
    canvas.text(&number, (x, y));
    badge
}

/// `numeral` on a dark disc in the middle of what shows of the picture `art` over the plate, whose
/// top edge is at `plate`, as Arena draws the new speed on speed's ability (`4KQXE9AfCUs`
/// 24:38.5).
fn draw_numeral(canvas: &mut Canvas, text: &mut Typesetter, art: Box2, plate: f32, numeral: u8) {
    let height = plate.min(art.bottom()) - art.y;
    let across = 0.82 * height;
    let disc = Box2 {
        x: art.x + (art.width - across) / 2.0,
        y: art.y + (height - across) / 2.0,
        width: across,
        height: across,
    };
    let rim = 0.05 * across;
    let solid = |rgb: Rgb| Shader::SolidColor(color(rgb, 1.0));
    canvas.fill_box(disc, across / 2.0, solid([0xb8, 0x9a, 0x5c]));
    let face = disc.inset(rim, rim, rim, rim);
    canvas.fill_box(face, face.width / 2.0, solid([0x0a, 0x09, 0x08]));
    let set = text.set(
        &numeral.to_string(),
        TextStyle {
            font: Font::CrimsonPro,
            weight: 700.0,
            size: 0.8 * across,
            line_height: 1.0,
            color: [0xf4, 0xef, 0xe4],
        },
        None,
        false,
    );
    canvas.text(
        &set,
        (
            disc.x + (across - set.width) / 2.0,
            disc.y + (across - set.height) / 2.0,
        ),
    );
}

/// Draws the uppercase label on its gold-edged tab and returns the bottom edge.
fn draw_tab(
    canvas: &mut Canvas,
    text: &mut Typesetter,
    area: Box2,
    (top, em): (f32, f32),
    (label, edge): (&str, Rgb),
    curved: bool,
) -> f32 {
    let label_em = 0.62 * em;
    let label = text.set_tab(
        label,
        TextStyle {
            font: Font::CrimsonPro,
            weight: 650.0,
            size: label_em,
            line_height: 1.1,
            color: [0xf2, 0xea, 0xd8],
        },
        if curved { 0.04 * label_em } else { 0.0 },
    );
    let tab = Box2 {
        x: area.x + (area.width - label.width) / 2.0 - 0.6 * label_em,
        y: top + 0.45 * label_em,
        width: label.width + 1.2 * label_em,
        height: label.height + if curved { 0.36 } else { 0.2 } * label_em,
    };
    canvas.fill_box(tab, tab.height / 2.0, Shader::SolidColor(color(edge, 1.0)));
    let inner = tab.inset(
        0.08 * label_em,
        0.08 * label_em,
        0.08 * label_em,
        0.08 * label_em,
    );
    let dark = vertical(
        inner,
        stops(&[
            (0.0, [0x3a, 0x36, 0x31], 1.0),
            (1.0, [0x1c, 0x1a, 0x17], 1.0),
        ]),
    );
    canvas.fill_box(inner, inner.height / 2.0, dark);
    canvas.text(
        &label,
        (
            tab.x + 0.6 * label_em,
            tab.y + if curved { 0.16 } else { 0.1 } * label_em,
        ),
    );
    tab.bottom()
}

fn clip_choice(canvas: &mut Canvas, card: Box2, fold: f32) {
    canvas.fill_box(
        Box2 {
            y: fold,
            height: card.bottom() - fold,
            ..card
        },
        0.0,
        Shader::SolidColor(color([0x0b, 0x0a, 0x09], 1.0)),
    );
    let Some(edge) = outline(
        card,
        [0.0475 * card.width, 0.035 * card.height],
        0.18 * card.height,
    ) else {
        return;
    };
    let Some(mut mask) = Mask::new(canvas.pixmap.width(), canvas.pixmap.height()) else {
        return;
    };
    mask.fill_path(&edge, FillRule::Winding, true, Transform::identity());
    canvas.pixmap.apply_mask(&mask);
}

/// The plate and the scan behind it have elliptical bottom corners that meet in the middle.
fn outline(area: Box2, [top_x, top_y]: [f32; 2], bottom_y: f32) -> Option<Path> {
    // A cubic's control point along the tangent to one quarter of an ellipse.
    const QUARTER: f32 = 0.552_284_8;
    let (left, top, right, bottom) = (area.x, area.y, area.right(), area.bottom());
    let mid = f32::midpoint(left, right);
    let lower = bottom - bottom_y;
    let across = area.width * 0.5 * QUARTER;
    let down = bottom_y * QUARTER;
    let mut edge = PathBuilder::new();
    edge.move_to(left + top_x, top);
    edge.line_to(right - top_x, top);
    edge.cubic_to(
        right - top_x * (1.0 - QUARTER),
        top,
        right,
        top + top_y * (1.0 - QUARTER),
        right,
        top + top_y,
    );
    edge.line_to(right, lower);
    edge.cubic_to(right, lower + down, mid + across, bottom, mid, bottom);
    edge.cubic_to(mid - across, bottom, left, lower + down, left, lower);
    edge.line_to(left, top + top_y);
    edge.cubic_to(
        left,
        top + top_y * (1.0 - QUARTER),
        left + top_x * (1.0 - QUARTER),
        top,
        left + top_x,
        top,
    );
    edge.close();
    edge.finish()
}
