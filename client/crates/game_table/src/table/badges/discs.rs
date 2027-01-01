//! Where a permanent's counter discs stand: one for each kind of counter, top to bottom down
//! the card's right edge, as Arena stands a counter on a permanent. The first stands just
//! below the name bar, or below the pile's count when the card stands for more than one
//! permanent. Each passes the card's right edge by the tuning's `overhang`, and none reaches
//! the row the power and toughness plaque sits in.

use game_art::badges::{Disc, Label, Mark, counters};
use glam::{Affine3A, Vec2};
use kit_base::data::BadgeTuning;
use kit_base::tokens::badge;
use kit_base::tokens::color;
use kit_frame::frame::FrameBuilder;
use vellum_protocol::protocol::ObjectView;

use super::{BUDGET, Badges, Draw, On, Plate, Sprite, faded, quad};

/// The column of discs on one card, in millimetres from the middle of its face, as the discs are
/// placed in turn.
#[derive(Clone, Copy, Debug)]
pub struct Column {
    /// The x of every disc's right edge.
    right: f32,
    /// The y of the next disc's top edge.
    top: f32,
    /// The lowest y a disc's bottom edge may reach: the plaque's top, less a gap.
    floor: f32,
    /// A disc's height, and its least width.
    size: f32,
    gap: f32,
}

impl Column {
    /// The column on a card whose face's top right corner is `corner`, with one millimetre of
    /// the badges' em being `em`, standing for `copies` permanents.
    #[must_use]
    pub fn new(tuning: &BadgeTuning, em: f32, corner: Vec2, copies: u64) -> Self {
        let disc = tuning.disc;
        let top = if copies > 1 {
            corner.y - (tuning.count.top + tuning.count.height + disc.gap) * em
        } else {
            corner.y - disc.top * em
        };
        let plaque = tuning.plaque;
        Self {
            right: corner.x + disc.overhang * em,
            top,
            floor: -corner.y + (plaque.bottom + plaque.height + disc.gap) * em,
            size: disc.size * em,
            gap: disc.gap * em,
        }
    }

    /// The middle and size of the next disc, whose count with its padding is `width` wide: a
    /// round disc, or a pill when the count is wider than a disc. None when it would reach the
    /// plaque's row, so that it and every disc after it are left out.
    pub fn next(&mut self, width: f32) -> Option<(Vec2, Vec2)> {
        if self.top - self.size < self.floor {
            return None;
        }
        let size = Vec2::new(width.max(self.size), self.size);
        let middle = Vec2::new(self.right - size.x / 2.0, self.top - size.y / 2.0);
        self.top -= self.size + self.gap;
        Some((middle, size))
    }
}

impl Badges {
    /// Draws the `×N` badge on a batched stack ability when `copies > 1`.
    pub(in crate::table) fn write_copies(&self, copies: u64, on: &On, builder: &mut FrameBuilder) {
        if copies > 1 {
            self.write_count(copies, on, builder);
        }
    }

    /// Draws the `×N` badge on a card that stands for `count` cards, even for one.
    pub(in crate::table) fn write_count(&self, count: u64, on: &On, builder: &mut FrameBuilder) {
        if self.pieces.is_empty() || count == 0 {
            return;
        }
        let card = on.pose.upward();
        let mut left = BUDGET;
        let corner = self.sizes().card.half();
        self.write_copies_badge(count, corner, (card, on), &mut left, builder);
    }

    /// Draws the `×N` count badge at the top right of a piled permanent or batched stack card.
    pub(super) fn write_copies_badge(
        &self,
        copies: u64,
        corner: Vec2,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let label = Label::copies(copies);
        let em = self.em();
        let count = self.tuning().count;
        let max_width = 2.0 * (corner.x - count.right * em);
        let (numerals, width) = self.fit_label(
            &label,
            count.numerals * em,
            count.padding * em,
            0.0,
            max_width,
        );
        let height = count.height * em;
        let right = corner.x - count.right * em;
        let top = corner.y - count.top * em;
        let plate = Plate {
            at: Vec2::new(right - width / 2.0, top - height / 2.0),
            size: Vec2::new(width, height),
            radius: count.radius * em,
            border: count.border * em,
            fill: badge::COUNT,
            edge: badge::COUNT_BORDER,
            numerals,
        };
        let _ = self.badge(&plate, (None, &label), (card, on), left, builder);
    }
}

impl Badges {
    /// Draws a Class's level discs, bright once reached, above the counters (`TbrYIs2juCw` 55:25).
    pub(super) fn write_discs(
        &self,
        object: &ObjectView,
        copies: u64,
        corner: Vec2,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        let disc = self.tuning().disc;
        let em = self.em();
        let numerals = disc.numerals * em;
        let mut column = Column::new(self.tuning(), em, corner, copies);
        let reached = (badge::PLAQUE_GOLD, badge::PLAQUE_BORDER, badge::PLAQUE_INK);
        let later = (
            badge::COUNTER_DISC_RIM,
            badge::COUNTER_DISC,
            color::WAY_DISABLED_INK,
        );
        let levels = object.class_level().into_iter().flat_map(|current| {
            (1..=object.class_level_count().unwrap_or(current)).map(move |level| {
                let (fill, edge, ink) = if level <= current { reached } else { later };
                let count = i64::from(level);
                (
                    Disc {
                        count,
                        ink,
                        sign: None,
                        mark: None,
                    },
                    fill,
                    edge,
                )
            })
        });
        let counters =
            counters(object).map(|shown| (shown, badge::COUNTER_DISC, badge::COUNTER_DISC_RIM));
        let signed = builder.colourblind();
        let max_width = 2.0 * corner.x;
        for (shown, fill, edge) in levels.chain(counters) {
            let label = Label::counter(shown, signed);
            let mark = shown.mark.and_then(|mark| match mark {
                Mark::Stun => self.stun,
                Mark::Shield => self.shield,
                Mark::Keyword(ability) => self.abilities.of(ability),
            });
            // A disc with a mark has room for it on its left and, so that the count stays in
            // the middle, the same room on its right.
            let slot = if mark.is_some() {
                disc.mark_slot * em
            } else {
                0.0
            };
            let (numerals, width) = self.fit_label(
                &label,
                numerals,
                disc.padding * em + slot,
                disc.size * em,
                max_width,
            );
            let Some((at, size)) = column.next(width) else {
                break;
            };
            let plate = Plate {
                at,
                size,
                radius: size.y / 2.0,
                border: disc.border * em,
                fill,
                edge,
                numerals,
            };
            if !self.badge(&plate, (None, &label), (card, on), left, builder) {
                break;
            }
            if let Some(sprite) = mark {
                self.write_disc_mark(sprite, &plate, (card, on), left, builder);
            }
        }
    }

    /// Draws a counter disc's mark at the left end of its `plate`, in the disc's pale ink.
    fn write_disc_mark(
        &self,
        sprite: Sprite,
        plate: &Plate,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) {
        if *left < 1 {
            return;
        }
        *left -= 1;
        let side = self.tuning().disc.mark_size * self.em();
        let middle = Vec2::new(
            plate.at.x - plate.size.x / 2.0
                + self.tuning().disc.mark_inset * self.em()
                + side / 2.0,
            plate.at.y,
        );
        builder.draw_over(
            on.band,
            Draw::icon(
                quad(card, middle, Vec2::splat(side), 2.0 * self.raise(&on.pose)),
                faded(badge::COUNTER_DISC_INK, on.opacity),
                sprite,
            ),
        );
    }
}
