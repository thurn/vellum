//! Cards separated into two piles (`TrayKind::Stacked`), and two piles of which a player chooses
//! one (`TrayKind::Choice`).
//!
//! Arena separates cards in two rows, the face-down pile's over the face-up pile's ("The top pile
//! will be face-down.", `QPaMM489gGE 1:02:44`). It offers the choice with the piles side by side,
//! each a tight fan of large cards over its label and its button (`QPaMM489gGE 1:01:24`). A layout
//! that gives the second of two piles a band of its own, as a phone's does, puts one pile over the
//! other for both.

use kit_space::arrange::screen::{ScreenFit, ScreenGroup};
use kit_ui::input::{Rect, Size};

use super::{Laid, SecondPile, TraySpace};

/// Two piles of `counts` cards, one over the other, each with room for every card.
pub(super) fn stacked(counts: [usize; 2], space: &TraySpace, span: (f32, f32)) -> Laid {
    let whole = whole(space, span);
    let height = ((whole.height - space.gap) / 2.0).max(0.0);
    let bands = space.second_band().map_or_else(
        || {
            let lower = whole.bottom() - height;
            [
                Rect { height, ..whole },
                Rect {
                    y: lower,
                    height,
                    ..whole
                },
            ]
        },
        |second| own_bands(whole, second),
    );
    let total = counts.iter().sum();
    lay(space.fit(), counts.map(|count| (count, total)), bands)
}

/// Where the label and button of a pile to choose stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChooseAt {
    /// Under the pile, the label over the button, as Arena has them.
    Under,
    /// Under the pile in one row, the label at the left and the button at the right, clear of the
    /// life total that stands between them on a phone.
    UnderInRow,
    /// At the pile's left, clear of the life total, where a small phone or one held sideways has
    /// no height for them under it.
    Beside,
}

impl TraySpace {
    /// Where the label and button of each pile to choose stand.
    #[must_use]
    pub fn choose_at(&self) -> ChooseAt {
        let Some(second) = self.second_band() else {
            return ChooseAt::Under;
        };
        // A phone's stage is as tall as its window, so a stage pixel is a logical point there. The
        // shorter band can be too low for a button under a card at its narrowest.
        let card = self.fit().size(self.least).y + 2.0 * self.gap;
        if self.height.min(second.height) < card + self.choose_button {
            ChooseAt::Beside
        } else {
            ChooseAt::UnderInRow
        }
    }

    /// How much of a pile's band its label and button take under it and beside it, on a stage of
    /// `per_point` stage pixels a logical point.
    fn choose_room(&self, wide: f32, per_point: f32) -> (f32, f32) {
        let button = self.choose_button * per_point;
        match self.choose_at() {
            ChooseAt::Under => (self.heading + button, 0.0),
            ChooseAt::UnderInRow => (button, 0.0),
            ChooseAt::Beside => (0.0, wide * 0.25), // scene-literals: 0.25 of the band holds a button.
        }
    }

    /// The room for the label and button of a pile to choose whose box is `area`, on a window
    /// `size`, all in logical points.
    #[must_use]
    pub fn choose_controls(&self, area: Rect, size: Size) -> Rect {
        let per_point = self.stage_height / size.height;
        let whole = self.on_window(size).0.width;
        let (under, beside) = self.choose_room(whole, per_point);
        if beside > 0.0 {
            Rect {
                x: area.x - beside,
                width: beside,
                ..area
            }
        } else {
            Rect {
                y: area.bottom(),
                height: under / per_point,
                ..area
            }
        }
    }
}

/// Two piles of `counts` cards to choose from, each in a box that leaves room for its label and
/// button (`TraySpace::choose_room`). There are `per_point` stage pixels a logical point.
pub(super) fn choice(
    counts: [usize; 2],
    space: &TraySpace,
    (span, per_point): ((f32, f32), f32),
) -> Laid {
    let whole = whole(space, span);
    let half = Rect {
        width: ((whole.width - space.gap) / 2.0).max(0.0),
        ..whole
    };
    let bands = space.second_band().map_or_else(
        || {
            let right = whole.right() - half.width;
            [half, Rect { x: right, ..half }]
        },
        |second| own_bands(whole, second),
    );
    let (under, beside) = space.choose_room(whole.width, per_point);
    let bands = bands.map(|band| Rect {
        x: band.x + beside,
        width: (band.width - beside).max(0.0),
        height: (band.height - under).max(0.0),
        ..band
    });
    // The cards are as large as their band: no narrower cap on a card's width than that.
    let fit = space.fit();
    let fit = ScreenFit {
        most: fit.most.max(bands[0].height / fit.aspect),
        ..fit
    };
    lay(fit, counts.map(|count| (count, count.max(1))), bands)
}

fn whole(space: &TraySpace, span: (f32, f32)) -> Rect {
    Rect {
        height: match space.second {
            SecondPile::Shared { piles_height } => piles_height.max(0.0),
            SecondPile::Own(_) => space.height.max(0.0),
        },
        ..space.region(span)
    }
}

fn own_bands(whole: Rect, second: super::Second) -> [Rect; 2] {
    [
        whole,
        Rect {
            y: second.y,
            height: second.height.max(0.0),
            ..whole
        },
    ]
}

/// Lays out each pile, its number of cards and its room, in a box in its band, with the row of
/// cards in the middle of the box as Arena has it.
fn lay(fit: ScreenFit, piles: [(usize, usize); 2], [first, second]: [Rect; 2]) -> Laid {
    let groups = piles.map(|(count, room)| ScreenGroup { count, room });
    let mut laid = Laid::of(Vec::new(), Vec::new());
    for mut group in fit.groups(&groups, first, Some(second), 0.0) {
        let row = &mut group.layout;
        let end = row.items.last().map_or(0.0, |item| item.rect.right());
        let shift = ((row.viewport.right() - end) / 2.0).max(0.0);
        for item in &mut row.items {
            item.rect.x += shift;
        }
        laid.boxes.push(group.bounds);
        laid.grid(group.layout);
    }
    laid
}
