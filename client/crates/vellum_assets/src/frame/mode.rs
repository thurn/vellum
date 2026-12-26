//! The chooser shows one mode. On the stack, emphasize the announced modes and fade the rest.

use kit_base::atlas::FaceSize;
use kit_text::text::fonts::Font;
use tiny_skia::{Pixmap, Shader};

use super::layout::{Box2, Geometry, TextStyle, Typesetter};
use super::paint::{Canvas, Rgb, color, mix};
use super::{FRAMES_DRAWN, INK, with_typesetter};
use crate::encode::dimensions;
use crate::faces::MatchFace;

/// Where a scan prints its rules box, as shares of the card's width (left, right) and height
/// (top, bottom). These are the modern frame's, measured on Kozilek's Command (MH3); an older
/// frame's box lies a little lower and narrower, and the cover still hides most of its words.
const SCAN_RULES: [f32; 4] = [0.074, 0.926, 0.625, 0.906];

/// The ink of a mode's words on a dark rules box, such as a showcase frame's.
pub(super) const LIGHT_INK: Rgb = [0xf3, 0xee, 0xe4];

/// `pixels`, a decoded scan of `face` at `size`, with the rules box covered in its own paper
/// color and the face's modes and/or declared X printed in it. The scan of an unsolved Case keeps
/// its own words, the last section's dimmed. Leaves the scan alone outside
/// the chooser and the stack.
#[must_use]
pub fn mode_over(pixels: Vec<u8>, face: &MatchFace, size: FaceSize) -> Vec<u8> {
    if face.mode.is_none() && face.declared_x.is_none() {
        return pixels;
    }
    let (width, height) = dimensions(size);
    let Some(size_of) = tiny_skia::IntSize::from_wh(width, height) else {
        return pixels;
    };
    // A decoded scan is opaque, so its pixels are already premultiplied.
    let Some(pixmap) = Pixmap::from_vec(pixels, size_of) else {
        return Vec::new();
    };
    FRAMES_DRAWN.with(|drawn| drawn.set(drawn.get() + 1));
    let case = super::case::is_case(face);
    let pixmap = if case {
        match super::case::dim_solved(pixmap) {
            Ok(dimmed) => return dimmed,
            Err(pixmap) => pixmap,
        }
    } else {
        pixmap
    };
    with_typesetter(|text| {
        let card = Geometry::new(size).card;
        let [left, right, top, bottom] = if case {
            super::case::SCAN_RULES
        } else {
            SCAN_RULES
        };
        let rules = Box2 {
            x: card.x + left * card.width,
            y: card.y + top * card.height,
            width: (right - left) * card.width,
            height: (bottom - top) * card.height,
        };
        let paper = paper(&pixmap, rules);
        let mut canvas = Canvas::new(pixmap);
        canvas.fill_box(rules, 0.0, Shader::SolidColor(color(paper, 1.0)));
        let ink = if luminance(paper) > 128.0 {
            INK
        } else {
            LIGHT_INK
        };
        let style = TextStyle {
            font: Font::CrimsonPro,
            weight: 500.0,
            size: 0.05 * card.width,
            line_height: 1.22,
            color: ink,
        };
        let pad = 0.015 * card.width;
        let room = rules.inset(pad, pad, pad, pad);
        if let Some(words) = face.mode.as_deref() {
            if let Some(printed) = face.text.rules.as_deref().filter(|s| *s != words) {
                draw_modes(
                    &mut canvas,
                    text,
                    room,
                    style,
                    paper,
                    printed,
                    words,
                    face.declared_x,
                );
            } else {
                draw_choice(&mut canvas, text, room, words, ink);
            }
        } else if let Some(x) = face.declared_x {
            let printed = face.text.rules.as_deref().unwrap_or("");
            draw_declared_x(&mut canvas, text, room, style, paper, printed, x);
        }
        canvas.pixmap.take()
    })
}

/// A chooser shows only one instruction, often on a small or dimmed face. Start
/// large enough for three lines in the rules box and rewrap longer instructions.
pub(super) fn draw_choice(
    canvas: &mut Canvas,
    text: &mut Typesetter,
    room: Box2,
    words: &str,
    ink: Rgb,
) {
    let style = TextStyle {
        font: Font::CrimsonPro,
        weight: 600.0,
        size: room.width * 0.13,
        line_height: 1.1,
        color: ink,
    };
    let set = text.set_block_to_fit(words, style, (room.width, room.height), false);
    let y = room.y + ((room.height - set.height) / 2.0).max(0.0);
    canvas.text(&set, (room.x, y));
}

/// Arena's blue callout ink for announced values (`X=2`, first chosen mode) in a rules box.
fn declared_x_style(style: TextStyle, paper: Rgb) -> TextStyle {
    TextStyle {
        weight: 750.0,
        color: if luminance(paper) > 128.0 {
            [0x0b, 0x43, 0x83]
        } else {
            [0x9b, 0xd9, 0xff]
        },
        ..style
    }
}

/// Draws `face`'s announced modes and/or declared X into `room` when present, returning `true`
/// if it handled the rules box.
pub(super) fn draw_rules_overlay(
    canvas: &mut Canvas,
    text: &mut Typesetter,
    room: Box2,
    style: TextStyle,
    paper: Rgb,
    face: &MatchFace,
) -> bool {
    let words = face.text.rules.as_deref().unwrap_or("");
    if let Some(chosen) = face.mode.as_deref() {
        if chosen == words {
            draw_choice(canvas, text, room, words, style.color);
        } else {
            draw_modes(
                canvas,
                text,
                room,
                style,
                paper,
                words,
                chosen,
                face.declared_x,
            );
        }
        return true;
    }
    if let Some(x) = face.declared_x {
        draw_declared_x(canvas, text, room, style, paper, words, x);
        return true;
    }
    false
}

/// Draws `X=<x>` in Arena's blue ink at the top of the rules box above `printed`, shrinking
/// every paragraph together to fit `room`.
pub(super) fn draw_declared_x(
    canvas: &mut Canvas,
    text: &mut Typesetter,
    room: Box2,
    style: TextStyle,
    paper: Rgb,
    printed: &str,
    x: u64,
) {
    let header = format!("X={x}");
    let mut lines = Vec::with_capacity(1 + printed.lines().count());
    lines.push((header.as_str(), declared_x_style(style, paper), None));
    lines.extend(printed.lines().map(|line| (line, style, None)));
    draw_lines(canvas, text, room, style.size, &lines);
}

/// The view gives the announced instructions, including each repetition. Match only
/// complete mode paragraphs. When Oracle and the view word a mode differently, or
/// a mode was picked twice, show the announced instructions verbatim instead of
/// guessing which bullets to color or losing the number of repetitions.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_modes(
    canvas: &mut Canvas,
    text: &mut Typesetter,
    room: Box2,
    style: TextStyle,
    paper: Rgb,
    printed: &str,
    announced: &str,
    declared_x: Option<u64>,
) {
    // A choose-one spell retains its heading. A reminder can precede it in print.
    let bulleted = announced.contains("\n• ");
    let picks: Vec<_> = announced
        .lines()
        .filter(|line| !line.is_empty() && (!bulleted || line.starts_with("• ")))
        .map(|line| line.strip_prefix("• ").unwrap_or(line))
        .collect();
    let header = declared_x.map(|x| format!("X={x}"));
    let mut lines: Vec<_> = printed.lines().map(|line| (line, style, None)).collect();
    let faint = mix(style.color, FADED, paper);
    if !(printed.lines()).any(|line| line.starts_with("• ") || line.starts_with("+ ")) {
        // No line is a mode, so `announced` is the printed text less the line of a way to
        // cast the spell that was not used, such as a gift's (`yL8aHeztXdY 20:17.0`) or
        // casualty's (`pKgGyMU878o 33:20.1`), which Arena dims.
        let mut said = announced.lines().peekable();
        for (line, ink, fade) in &mut lines {
            if said.next_if_eq(line).is_none() {
                ink.color = faint;
                *fade = Some(paper);
            }
        }
        if let Some(header) = header.as_deref() {
            lines.insert(0, (header, declared_x_style(style, paper), None));
        }
        draw_lines(canvas, text, room, style.size, &lines);
        return;
    }
    // Nothing announced leaves every option dimmed, as on a Siege that chose no word of its own.
    let mut matched = announced.is_empty() || !picks.is_empty();
    for (line, ink, fade) in &mut lines {
        if line.starts_with("• ") || line.starts_with("+ ") {
            ink.color = faint;
            *fade = Some(paper);
        }
    }
    for (index, pick) in picks.iter().enumerate() {
        let mut candidates = lines.iter_mut().filter(|(line, ..)| {
            line.strip_prefix("• ")
                .or_else(|| line.starts_with("+ ").then_some(*line))
                == Some(*pick)
        });
        let Some((_, ink, fade)) = candidates.next() else {
            matched = false;
            break;
        };
        if candidates.next().is_some() || picks[..index].contains(pick) {
            matched = false;
            break;
        }
        *fade = None;
        ink.weight = 750.0;
        ink.color = match (luminance(paper) > 128.0, index % 2) {
            (true, 0) => [0x0b, 0x43, 0x83],
            (true, _) => [0x82, 0x36, 0x04],
            (false, 0) => [0x9b, 0xd9, 0xff],
            (false, _) => [0xff, 0xca, 0x6b],
        };
    }
    if !matched {
        if let Some(header) = header.as_deref() {
            let mut fallback = Vec::with_capacity(1 + announced.lines().count());
            fallback.push((header, declared_x_style(style, paper), None));
            fallback.extend(announced.lines().map(|line| (line, style, None)));
            draw_lines(canvas, text, room, style.size, &fallback);
        } else {
            let set = text.set_block_to_fit(announced, style, (room.width, room.height), false);
            canvas.text(
                &set,
                (room.x, room.y + (room.height - set.height).max(0.0) / 2.0),
            );
        }
        return;
    }
    if let Some(header) = header.as_deref() {
        lines.insert(0, (header, declared_x_style(style, paper), None));
    }
    draw_lines(canvas, text, room, style.size, &lines);
}

/// How much of its ink a faded line keeps over the paper.
pub(super) const FADED: f32 = 0.38;

/// Draws `lines` one under another, each in its style. A faded line gives the paper its mana
/// symbols fade into.
fn draw_lines(
    canvas: &mut Canvas,
    text: &mut Typesetter,
    room: Box2,
    initial_size: f32,
    lines: &[(&str, TextStyle, Option<Rgb>)],
) {
    // All paragraphs shrink together, so wrapped lines keep the same weight and size.
    let mut size = initial_size;
    for attempt in 0..=8 {
        let blocks: Vec<_> = lines
            .iter()
            .map(|(line, ink, fade)| {
                let mut set = text.set(line, TextStyle { size, ..*ink }, Some(room.width), false);
                if let Some(paper) = fade {
                    set.fade_symbols(FADED, *paper);
                }
                set
            })
            .collect();
        let height: f32 = blocks.iter().map(|block| block.height).sum();
        if height <= room.height + 0.5 || attempt == 8 {
            let mut y = room.y + (room.height - height).max(0.0) / 2.0;
            for block in blocks {
                canvas.text(&block, (room.x, y));
                y += block.height;
            }
            break;
        }
        size *= (room.height / height).sqrt() * 0.98;
    }
}

/// The paper color of a box on a scan (the rules box, or the type bar): the median of its
/// pixels, which are mostly paper around the printed words, so the cover matches a white, grey
/// or dark box alike.
pub(super) fn paper(pixmap: &Pixmap, area: Box2) -> Rgb {
    let (x0, y0) = (area.x.max(0.0) as u32, area.y.max(0.0) as u32);
    let x1 = (area.right() as u32).min(pixmap.width());
    let y1 = (area.bottom() as u32).min(pixmap.height());
    let mut samples: Vec<Rgb> = (y0..y1)
        .step_by(2)
        .flat_map(|y| (x0..x1).step_by(2).map(move |x| (x, y)))
        .filter_map(|(x, y)| pixmap.pixel(x, y))
        .map(|pixel| [pixel.red(), pixel.green(), pixel.blue()])
        .collect();
    if samples.is_empty() {
        return [0xf0, 0xeb, 0xe0];
    }
    samples.sort_by(|a, b| luminance(*a).total_cmp(&luminance(*b)));
    samples[samples.len() / 2]
}

pub(super) fn luminance([r, g, b]: Rgb) -> f32 {
    0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)
}
