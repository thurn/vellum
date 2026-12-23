//! The scroll that shows a Saga while one of its chapter abilities is on the stack: parchment
//! between two rolls, with the Saga's art on it and an empty margin at the left for the chapters'
//! numerals, which the table draws because they change while the scroll is open.

use kit_base::atlas::FaceSize;
use tiny_skia::{FilterQuality, PathBuilder, Pattern, Pixmap, SpreadMode, Transform};

use super::layout::{Box2, Geometry};
use super::look::{Look, texture};
use super::paint::{Canvas, Rgb, color, mix, stops, vertical};
use crate::faces::FaceText;

/// Where a Saga's scan prints its art, as shares of the card's width (left, right) and height
/// (top, bottom), measured on Fable of the Mirror-Breaker (NEO) and Urza's Saga (MH2).
const SAGA_ART: [f32; 4] = [0.503, 0.920, 0.1145, 0.8365];
/// The same for a Saga that is a creature, whose reminder text spans the top of the card,
/// measured on Summon: Shiva and Summon: Primal Odin (FIN).
const CREATURE_ART: [f32; 4] = [0.503, 0.917, 0.2115, 0.755];

/// The parchment, as shares of the texture's width and height.
const SHEET: [f32; 4] = [0.06, 0.94, 0.045, 0.955];
/// The art's room on the parchment, as shares of the texture's width and height. The margin at
/// its left holds the numerals (`numerals` in `data/client/chapter-scroll.json`).
const ROOM: [f32; 4] = [0.27, 0.90, 0.10, 0.90];
/// How high each roll is, as a share of the texture's height.
const ROLL: f32 = 0.065;

/// The parchment's color, lightly tinted with the card's, and its color near the rolls.
const PARCHMENT: Rgb = [0xef, 0xe2, 0xc4];
const PARCHMENT_EDGE: Rgb = [0xc8, 0xaa, 0x78];

/// Vellum's gold, on the knobs of the rolls and round the art.
const GOLD: Rgb = [0xc9, 0xa3, 0x5c];

fn part(card: Box2, [left, right, top, bottom]: [f32; 4]) -> Box2 {
    Box2 {
        x: card.x + left * card.width,
        y: card.y + top * card.height,
        width: (right - left) * card.width,
        height: (bottom - top) * card.height,
    }
}

/// The scroll of the Saga that `picture` shows, on a clear texture. `scan` says that `picture` is
/// the Saga's scan rather than Vellum's drawn frame, whose art lies elsewhere.
pub(super) fn draw_scroll(
    picture: &Pixmap,
    text: &FaceText,
    look: &Look,
    (size, scan): (FaceSize, bool),
) -> Pixmap {
    let g = Geometry::new(size);
    let clear = Pixmap::new(picture.width(), picture.height()).expect("a face has an area");
    let mut canvas = Canvas::new(clear);
    let shares = if text.power.is_some() {
        CREATURE_ART
    } else {
        SAGA_ART
    };
    let printed = part(g.card, shares);
    let source = if scan {
        printed
    } else {
        // The drawn frame's art is a stand-in painting: take the middle of it, in the shape of
        // the printed art.
        let width = (g.art.height * printed.width / printed.height).min(g.art.width);
        Box2 {
            x: g.art.x + (g.art.width - width) / 2.0,
            width,
            ..g.art
        }
    };
    draw_sheet(&mut canvas, g.card, look, g.em);
    draw_art(&mut canvas, part(g.card, ROOM), picture, source, g.em);
    for top in [true, false] {
        draw_roll(&mut canvas, g.card, look, top);
    }
    canvas.pixmap
}

/// The parchment, its long edges a little uneven.
fn draw_sheet(canvas: &mut Canvas, card: Box2, look: &Look, em: f32) {
    const STEPS: u8 = 48;
    let sheet = part(card, SHEET);
    let uneven = |step: u8, phase: f32| {
        let along = f32::from(step) * 0.61 + phase;
        (along.sin() + 0.6 * (along * 2.7).sin()) * 0.0045 * card.width
    };
    let y = |step: u8| sheet.y + sheet.height * f32::from(step) / f32::from(STEPS);
    let mut edge = PathBuilder::new();
    edge.move_to(sheet.x + uneven(0, 0.0), y(0));
    for step in 1..=STEPS {
        edge.line_to(sheet.x + uneven(step, 0.0), y(step));
    }
    for step in (0..=STEPS).rev() {
        edge.line_to(sheet.right() + uneven(step, 2.0), y(step));
    }
    edge.close();
    let Some(edge) = edge.finish() else {
        return;
    };
    let light = mix(look.paper[0], 0.25, PARCHMENT);
    let worn = mix(mix(look.paper[1], 0.35, PARCHMENT_EDGE), 0.85, look.band);
    let fill = vertical(
        sheet,
        stops(&[
            (0.0, worn, 1.0),
            (0.16, light, 1.0),
            (0.84, light, 1.0),
            (1.0, worn, 1.0),
        ]),
    );
    canvas.fill(Some(&edge), fill);
    texture(canvas, &edge, look, em);
}

/// `source` of `picture`, whole and in its own proportions, as large as `room` holds.
fn draw_art(canvas: &mut Canvas, room: Box2, picture: &Pixmap, source: Box2, em: f32) {
    let scale = (room.width / source.width).min(room.height / source.height);
    let (width, height) = (source.width * scale, source.height * scale);
    let art = Box2 {
        x: room.x + (room.width - width) / 2.0,
        y: room.y + (room.height - height) / 2.0,
        width,
        height,
    };
    let place = Transform::from_translate(-source.x, -source.y)
        .post_scale(scale, scale)
        .post_translate(art.x, art.y);
    let pattern = Pattern::new(
        picture.as_ref(),
        SpreadMode::Pad,
        FilterQuality::Bicubic,
        1.0,
        place,
    );
    canvas.fill_box(art, 0.0, pattern);
    canvas.edge_outside(art, 0.0, 0.06 * em, color([0x14, 0x12, 0x10], 1.0));
    let frame = art.inset(-0.06 * em, -0.06 * em, -0.06 * em, -0.06 * em);
    canvas.edge_outside(frame, 0.0, 0.08 * em, color(GOLD, 1.0));
}

/// The roll at the top or the bottom of the parchment, with a gold knob at each end.
fn draw_roll(canvas: &mut Canvas, card: Box2, look: &Look, top: bool) {
    let height = ROLL * card.height;
    let y = if top { card.y } else { card.bottom() - height };
    let across = |left: f32, tall: f32| Box2 {
        x: card.x + left * card.width,
        y: y + height * (1.0 - tall) / 2.0,
        width: (1.0 - 2.0 * left) * card.width,
        height: height * tall,
    };
    let round = |area: Box2, light: Rgb, dark: Rgb| {
        let shade = mix(dark, 0.45, [0x10, 0x0c, 0x08]);
        vertical(
            area,
            stops(&[
                (0.0, dark, 1.0),
                (0.32, light, 1.0),
                (0.7, dark, 1.0),
                (1.0, shade, 1.0),
            ]),
        )
    };
    let knobs = across(0.0, 0.62);
    let knob = round(knobs, [0xf6, 0xe2, 0xae], GOLD);
    canvas.fill_box(knobs, knobs.height / 2.0, knob);
    let roll = across(0.03, 1.0);
    let paper = round(roll, look.paper[0], look.band);
    canvas.fill_box(roll, roll.height * 0.35, paper);
    let line = 0.0035 * card.width;
    canvas.edge_inside(roll, roll.height * 0.35, line, color(look.edge, 0.7));
}
