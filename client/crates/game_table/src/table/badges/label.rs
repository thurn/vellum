//! The numbers and names on badges: how wide they are, and how their glyphs are written onto a
//! card.

use game_art::badges::{Label, Tone};
use glam::{Affine3A, Vec2};

use super::named::Name;
use super::{Badges, Draw, On, Plate, Sprite, faded, panel, quad};
use kit_frame::frame::FrameBuilder;
use kit_text::text::{Block, PlacedGlyph, TypeStyle, glyph_key};

impl Badges {
    /// How wide `label` is with numerals `numerals` millimetres high.
    pub(super) fn width(&self, label: &Label, numerals: f32) -> f32 {
        let points: f32 = label
            .pieces()
            .iter()
            .map(|piece| self.pieces[piece.glyph].width)
            .sum();
        points * numerals / self.style().size
    }

    /// Fits `label` into a badge between `min_width` and `max_width`, shrinking its numeral
    /// height proportionally only when the unscaled label plus `padding` on each side would
    /// exceed `max_width`.
    pub(super) fn fit_label(
        &self,
        label: &Label,
        numerals: f32,
        padding: f32,
        min_width: f32,
        max_width: f32,
    ) -> (f32, f32) {
        let natural = self.width(label, numerals);
        let max_text = (max_width - 2.0 * padding).max(0.0);
        let scale = if natural > max_text && natural > 0.0 {
            max_text / natural
        } else {
            1.0
        };
        let width = (natural * scale + 2.0 * padding)
            .max(min_width)
            .min(max_width);
        (numerals * scale, width)
    }

    /// Writes `plate` and, centred on it, `name` if any and then `label`, onto `card`, taking
    /// from the card's `left` budget first and any overflow from the frame's shared text pool.
    /// Returns whether the records fit.
    pub(super) fn badge(
        &self,
        plate: &Plate,
        (name, label): (Option<&Name>, &Label),
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) -> bool {
        let bars = if builder.colourblind() {
            label.tone_bar_count()
        } else {
            0
        };
        let records = 1
            + bars
            + name.map_or(0, |name| name.block.glyphs.len())
            + label
                .pieces()
                .iter()
                .map(|piece| self.pieces[piece.glyph].glyphs.len())
                .sum::<usize>();
        let from_card = records.min(*left);
        let overflow = records - from_card;
        if overflow > 0 && !builder.take_text_room(overflow) {
            return false;
        }
        *left -= from_card;
        panel(plate, (card, on, self.raise(&on.pose)), builder);
        let width = name.map_or(0.0, Name::width) + self.width(label, plate.numerals);
        let mut x = plate.at.x - width / 2.0;
        if let Some(name) = name {
            let pen = Vec2::new(x, plate.at.y + name.size / 2.0);
            let glyphs = (name.block, name.style, name.size / name.style.size);
            self.text(glyphs, pen, name.ink, (card, on), builder);
            x += name.width();
        }
        // Millimetres per point, and the text box's top left corner.
        let k = plate.numerals / self.style().size;
        let mut pen = Vec2::new(x, plate.at.y + plate.numerals / 2.0);
        let mut run: Option<(Tone, [u8; 4], Vec2, Vec2)> = None;
        for &piece in label.pieces() {
            let block = &self.pieces[piece.glyph];
            let bounds = self.text(
                (block, self.style(), k),
                pen,
                piece.ink,
                (card, on),
                builder,
            );
            if bars > 0 {
                if let Some((tone, ink, min, max)) = run {
                    if tone == piece.tone {
                        if let Some((b_min, b_max)) = bounds {
                            run = Some((tone, ink, min.min(b_min), max.max(b_max)));
                        }
                    } else {
                        self.write_tone_bar(
                            tone,
                            ink,
                            (min, max),
                            plate.numerals,
                            (card, on),
                            builder,
                        );
                        run = bounds
                            .filter(|_| piece.tone != Tone::Printed)
                            .map(|(b_min, b_max)| (piece.tone, piece.ink, b_min, b_max));
                    }
                } else if piece.tone != Tone::Printed
                    && let Some((b_min, b_max)) = bounds
                {
                    run = Some((piece.tone, piece.ink, b_min, b_max));
                }
            }
            pen.x += block.width * k;
        }
        if let Some((tone, ink, min, max)) = run {
            self.write_tone_bar(tone, ink, (min, max), plate.numerals, (card, on), builder);
        }
        true
    }

    /// Draws the colourblind overline or underline for a raised or lowered number's glyphs.
    fn write_tone_bar(
        &self,
        tone: Tone,
        ink: [u8; 4],
        (min, max): (Vec2, Vec2),
        numerals: f32,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) {
        let plaque = self.tuning().plaque;
        let thickness = plaque.bar_thickness * numerals;
        let gap = plaque.bar_gap * numerals;
        let y = match tone {
            Tone::Up => max.y + gap + thickness / 2.0,
            Tone::Down => min.y - gap - thickness / 2.0,
            Tone::Printed => return,
        };
        let at = Vec2::new(f32::midpoint(min.x, max.x), y);
        let size = Vec2::new(max.x - min.x, thickness);
        let raise = self.raise(&on.pose);
        builder.draw_over(
            on.band,
            Draw::panel(
                quad(card, at, size, 2.0 * raise),
                faded(ink, on.opacity),
                [0; 4],
                size,
                0.0,
                0.0,
            ),
        );
    }

    /// Writes the glyphs of `block`, shaped in `style` and drawn at `k` millimetres a point,
    /// with the top left corner of its text box at `pen`, in `ink`, onto `card`. Returns their
    /// bounding box in card-local millimetres if any glyph was drawn.
    pub(super) fn text(
        &self,
        (block, style, k): (&Block, TypeStyle, f32),
        pen: Vec2,
        ink: [u8; 4],
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) -> Option<(Vec2, Vec2)> {
        self.glyphs(
            (block, style),
            &block.glyphs,
            (pen, k, ink),
            (card, on),
            builder,
        )
    }

    /// Writes `glyphs` of `block`, shaped in `style`, onto `card` in `ink`, with their text box's top
    /// left corner at `pen` on the card's face and `k` millimetres to the point. They lie on the
    /// panel written just before them, so they are drawn over it (`FrameBuilder::draw_over`).
    /// A mana symbol is written as its glyph alone, in the style of its own run, with no disc.
    /// Returns their bounding box in card-local millimetres if any glyph was drawn.
    pub(super) fn glyphs(
        &self,
        (block, style): (&Block, TypeStyle),
        glyphs: &[PlacedGlyph],
        (pen, k, ink): (Vec2, f32, [u8; 4]),
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) -> Option<(Vec2, Vec2)> {
        let scale = self.scale;
        let raise = self.raise(&on.pose);
        let mut bounds: Option<(Vec2, Vec2)> = None;
        for glyph in glyphs {
            let style = match glyph.run {
                0 => style,
                run => block.run(run).style,
            };
            let Some(placed) = self
                .glyphs
                .get(glyph_key(glyph.font, style, scale, glyph.glyph))
            else {
                continue;
            };
            let [_, _, w, h] = placed.rect;
            let size = Vec2::new(f32::from(w), f32::from(h)) / scale * k;
            let top_left = Vec2::new(
                glyph.x + f32::from(placed.bearing[0]) / scale,
                glyph.y + f32::from(placed.bearing[1]) / scale,
            );
            let at = pen
                + Vec2::new(
                    top_left.x * k + size.x / 2.0,
                    -top_left.y * k - size.y / 2.0,
                );
            let half = size / 2.0;
            bounds = Some(match bounds {
                Some((min, max)) => (min.min(at - half), max.max(at + half)),
                None => (at - half, at + half),
            });
            builder.draw_over(
                on.band,
                Draw::glyph(
                    quad(card, at, size, 2.0 * raise),
                    faded(ink, on.opacity),
                    Sprite {
                        page: placed.page,
                        rect: placed.rect,
                    },
                ),
            );
        }
        bounds
    }
}
