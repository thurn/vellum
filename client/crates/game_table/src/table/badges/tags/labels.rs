//! Where the labels at a card's foot and top go, and how each line of [`Tags`](super::Tags) is
//! drawn there.

use glam::{Affine3A, Vec2};
use kit_base::tokens::{badge, color};
use kit_frame::frame::FrameBuilder;

use super::super::{Badges, On, Plate, panel};
use super::{Line, copy_style, note_left, note_style};

/// Where the next label or tile at a card's foot goes, in millimetres from the face's middle.
pub(in crate::table::badges) struct Foot {
    /// Where a row starts.
    start: f32,
    /// The next one's left edge.
    pub x: f32,
    /// Where the room at the foot ends, at the plaque.
    end: f32,
    /// The bottom of the current row above the plaque's top, or none in the row at the foot.
    raised: Option<f32>,
    /// The height of the tallest one in the current row.
    tall: f32,
}

impl Foot {
    pub fn new(start: f32, end: f32) -> Foot {
        Foot {
            start,
            x: start,
            end,
            raised: None,
            tall: 0.0,
        }
    }

    /// The left edge of a label or tile of `size`, `gap` before the one after it, and how far
    /// above the plaque's top its middle is, or none for one in the row at the foot. One that
    /// would run into the plaque, or past the card's edge at `edge` above it, starts a row above.
    pub(super) fn next(&mut self, size: Vec2, gap: f32, edge: f32) -> (f32, Option<f32>) {
        let end = if self.raised.is_none() {
            self.end
        } else {
            edge
        };
        if self.x + size.x > end && (self.raised.is_none() || self.x > self.start) {
            self.x = self.start;
            self.raised = Some(self.raised.map_or(0.0, |bottom| bottom + self.tall) + gap);
            self.tall = 0.0;
        }
        let x = self.x;
        self.x += size.x + gap;
        self.tall = self.tall.max(size.y);
        (x, self.raised.map(|bottom| bottom + size.y / 2.0))
    }
}

impl Badges {
    /// Writes the label `line` of a copy or a status onto `card` at `foot`, in a row above the
    /// plaque when the foot has no room left for it.
    pub(in crate::table::badges) fn foot_label(
        &self,
        line: &Line,
        foot: &mut Foot,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) {
        let gap = self.tuning().copy.padding_x * self.em();
        let size = self.copy_size(line);
        let at = self.foot_place(size, gap, foot);
        let _ = self.copy_label_at(line, at, (card, on), builder);
    }

    /// Takes the next place at `foot` for a label or tile of `size`, `gap` before the one after
    /// it: its left edge and its middle's height, in millimetres from the face's middle.
    pub(in crate::table::badges) fn foot_place(
        &self,
        size: Vec2,
        gap: f32,
        foot: &mut Foot,
    ) -> Vec2 {
        let (x, raised) = foot.next(size, gap, -foot.start);
        let (counter, plaque) = (self.tuning().counter, self.tuning().plaque);
        let middle = match raised {
            None => (counter.bottom + counter.height / 2.0) * self.em(),
            Some(raised) => (plaque.bottom + plaque.height) * self.em() + raised,
        };
        Vec2::new(x, middle - self.sizes().card.height / 2.0)
    }

    /// Writes a label in a copy label's style near the top right of
    /// `card`, under its mana cost, where a card in the hand row shows it: the foot of a hand
    /// card lies below the window's edge.
    pub(in crate::table::badges) fn top_label(
        &self,
        line: &Line,
        offset: &mut f32,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) {
        let size = self.copy_size(line);
        let half = self.sizes().card.half();
        let x = half.x - self.tuning().counter.left * self.em() - size.x;
        let middle = half.y - self.tuning().note.top * self.em() - size.y / 2.0 - *offset;
        *offset += size.y + self.tuning().copy.padding_y * self.em();
        let _ = self.copy_label_at(line, Vec2::new(x, middle), (card, on), builder);
    }

    /// The size of a copy label's plate around `line`, in millimetres.
    fn copy_size(&self, line: &Line) -> Vec2 {
        let text = self.tuning().copy.text * self.em();
        let k = text / self.tuning().copy.points;
        let border = self.tuning().copy.border * self.em();
        Vec2::new(
            line.block.width * k + 2.0 * (self.tuning().copy.padding_x * self.em() + border),
            text * self.tuning().copy.line_height
                + 2.0 * (self.tuning().copy.padding_y * self.em() + border),
        )
    }

    /// A copy or status label with its left edge at `at.x` and its middle at `at.y`.
    fn copy_label_at(
        &self,
        line: &Line,
        Vec2 { x, y: middle }: Vec2,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) -> f32 {
        if !builder.take_text_room(1 + line.kept) {
            return 0.0;
        }
        let text = self.tuning().copy.text * self.em();
        let k = text / self.tuning().copy.points;
        let border = self.tuning().copy.border * self.em();
        let size = self.copy_size(line);
        let plate = Plate {
            at: Vec2::new(x + size.x / 2.0, middle),
            size,
            radius: self.tuning().copy.radius * self.em(),
            border,
            fill: line.palette.0,
            edge: badge::COPY_BORDER,
            numerals: text,
        };
        panel(&plate, (card, on, self.raise(&on.pose)), builder);
        let pen = Vec2::new(
            x + border + self.tuning().copy.padding_x * self.em(),
            middle + text / 2.0,
        );
        let glyphs = &line.block.glyphs[..line.kept];
        self.glyphs(
            (&line.block, copy_style(self.tuning())),
            glyphs,
            (pen, k, line.palette.1),
            (card, on),
            builder,
        );
        size.x
    }

    /// Writes a permanent's note or chosen value, `line`, onto `card` on a panel across its
    /// top, if the frame has room for its records, and says whether it did.
    pub(in crate::table::badges) fn note(
        &self,
        line: &Line,
        (card, on): (Affine3A, &On),
        builder: &mut FrameBuilder,
    ) -> bool {
        let ellipsis = line.ellipsis.zip(self.tags.ellipsis());
        let records = 1 + line.kept + ellipsis.map_or(0, |(_, block)| block.glyphs.len());
        if !builder.take_text_room(records) {
            return false;
        }
        let text = self.tuning().note.text * self.em();
        let k = text / self.tuning().note.points;
        let size = Vec2::new(
            self.sizes().card.width - 2.0 * self.tuning().note.side * self.em(),
            text * self.tuning().note.line_height + 2.0 * self.tuning().note.padding_y * self.em(),
        );
        let top = self.sizes().card.height / 2.0 - self.tuning().note.top * self.em();
        let plate = Plate {
            at: Vec2::new(0.0, top - size.y / 2.0),
            size,
            radius: self.tuning().note.radius * self.em(),
            border: 0.0,
            fill: badge::NOTE,
            edge: badge::NOTE,
            numerals: text,
        };
        panel(&plate, (card, on, self.raise(&on.pose)), builder);
        let left = note_left(line, ellipsis.map(|(at, block)| (at, block.width)), k);
        let pen = Vec2::new(left, plate.at.y + text / 2.0);
        let ink = (pen, k, color::TYPE);
        let glyphs = &line.block.glyphs[..line.kept];
        let style = note_style(self.tuning());
        self.glyphs((&line.block, style), glyphs, ink, (card, on), builder);
        if let Some((at, block)) = ellipsis {
            let pen = (pen + Vec2::new(at * k, 0.0), k, color::TYPE);
            self.glyphs((block, style), &block.glyphs, pen, (card, on), builder);
        }
        true
    }
}
