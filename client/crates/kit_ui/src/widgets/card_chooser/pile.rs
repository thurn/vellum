//! The copies of the choices already picked, and the pile that a press takes one back from.

use kit_base::tokens::{color, ratio, size};
use kit_frame::frame::Role;

use super::{Choice, Panel, caption_text};
use crate::element::{Align, Element, Justify, Overflow, Position, column, row};
use kit_base::tokens::type_style;

/// The picks made so far, by choice.
pub struct Picks<'a, T> {
    /// How many times each choice was picked.
    pub counts: &'a [u8],
    /// For each choice, the press that takes back one pick of it. The copies then lie in a pile,
    /// each over the one before it, and each is a button. Without it they stand side by side.
    pub take_back: Option<&'a [Option<T>]>,
    /// How many picks the pile must have room for.
    pub most: u8,
}

// A derive would ask that `T` be `Copy`, though this only borrows it.
impl<T> Clone for Picks<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Picks<'_, T> {}

/// How far each of `count` cards, each `wide`, lies from the one under it in a pile with `room`
/// from end to end. A card shows at least `least` points of its edge, so that it can be pressed.
pub(super) fn step(count: usize, wide: f32, room: f32, least: f32) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "a few picks")]
    let later = count.saturating_sub(1).max(1) as f32;
    (wide * ratio::CHOOSER_PILE_STEP)
        .min((room - wide) / later)
        .max(least.min(wide))
        // Whole points, so that rounding never lays one button's edge over the next.
        .floor()
}

impl Panel {
    /// A copy `wide` by `tall` of each pick in `counts`, side by side in the order of `choices`.
    pub(super) fn thumbnails<T>(
        &self,
        choices: &[(Choice<'_>, Option<T>)],
        counts: &[u8],
        (wide, tall): (f32, f32),
    ) -> Element {
        let picks = (choices.iter().zip(counts))
            .flat_map(|((choice, _), &count)| std::iter::repeat_n(*choice, usize::from(count)));
        row()
            .name("picked modes")
            .width(self.area.width)
            .height(tall)
            .gap(self.gap)
            .children(
                picks
                    .enumerate()
                    .map(|(i, choice)| picked_card(choice, wide, tall, i + 1)),
            )
    }

    /// How much room a pile has left of the two actions in the middle of their line.
    pub(super) fn room_beside_actions(&self) -> f32 {
        let actions = 2.0 * size::BUTTON_MIN_WIDTH + self.gap;
        (self.area.width - actions) / 2.0 - self.gap
    }

    /// How wide each card of a pile of up to `most` is beside the actions, where a choice is
    /// `width` wide and each card shows at least `least` points of its edge. `None` where the
    /// cards would be smaller than thumbnails under the choices are.
    pub(super) fn pile_card_beside(&self, most: u8, width: f32, least: f32) -> Option<f32> {
        let edges = f32::from(most.saturating_sub(1)) * least;
        let wide = (width * ratio::CHOOSER_PILE_SCALE).min(self.room_beside_actions() - edges);
        (self.landscape && wide >= (width * ratio::CHOOSER_PICK_SCALE).max(least)).then_some(wide)
    }

    /// Whether content `stacked` high is too tall for the panel of a window wide enough to put
    /// the actions beside the choices.
    pub(super) fn sideways(&self, stacked: f32) -> bool {
        self.landscape && stacked > self.area.height
    }

    /// The choices beside a column of the actions and the pile under them, for a phone held
    /// sideways. The pile keeps its height while it is empty, so a first pick moves nothing.
    pub(super) fn pile_under_actions(
        self,
        options: Element,
        pile: Element,
        actions: impl IntoIterator<Item = Element>,
    ) -> Element {
        row()
            .gap(self.gap)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(options)
            .child(
                column()
                    .gap(self.gap)
                    .align_items(Align::Start)
                    .child(row().gap(self.gap).children(actions))
                    .child(pile),
            )
    }

    /// The choices over one line that holds the actions in its middle and the top of the pile at
    /// its left end, as Arena lays them out (sPb-ekv9d1c 1:12:44.0).
    pub(super) fn pile_beside_actions(
        self,
        options: Element,
        pile: Option<Element>,
        actions: impl IntoIterator<Item = Element>,
    ) -> Element {
        let mut foot = row()
            .width(self.area.width)
            .height(self.button_height)
            .shrink(0.0)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(row().gap(self.gap).children(actions));
        if let Some(pile) = pile {
            foot = foot.child(pile.position(Position::Absolute).inset([
                Some(0.0),
                None,
                None,
                Some(0.0),
            ]));
        }
        column()
            .gap(self.gap)
            .align_items(Align::Center)
            .child(options)
            .child(foot)
    }
}

/// A card for each pick in `counts`, in the order of `choices`, each over the one before it and
/// `step` to its right.
pub(super) fn pile<T: Clone + PartialEq + std::fmt::Debug + 'static>(
    choices: &[(Choice<'_>, Option<T>)],
    counts: &[u8],
    take_back: &[Option<T>],
    (wide, tall): (f32, f32),
    step: f32,
) -> Element {
    let picks = (choices.iter().zip(counts).zip(take_back)).flat_map(
        |(((choice, _), &count), take_back)| {
            std::iter::repeat_n((*choice, take_back), usize::from(count))
        },
    );
    let count: usize = counts.iter().map(|&n| usize::from(n)).sum();
    row()
        .name("picked modes")
        .height(tall)
        .children(picks.enumerate().map(|(i, (choice, take_back))| {
            // Each button is only the part of its card that the next one leaves in view, so the
            // buttons stand side by side and each is pressed where its card shows. Whole-point
            // widths keep the centered row on an exact binary fraction so adjacent buttons never
            // overlap by a rounding ULP.
            let shown = if i + 1 == count {
                wide.floor()
            } else {
                step.min(wide).floor()
            };
            let mut card = picked_card(choice, wide, tall, i + 1);
            let edge = Element::new(Role::Button)
                .name(&card.name)
                .background([0; 4])
                .border(([0; 4], 0.0))
                .width(shown)
                .height(tall)
                .shrink(0.0)
                .overflow(Overflow::Clip);
            "face".clone_into(&mut card.name);
            let edge = edge.child(card);
            match take_back {
                Some(press) => edge.on_press(press.clone()),
                None => edge,
            }
        }))
}

pub(super) fn picked_card(choice: Choice<'_>, width: f32, height: f32, pick: usize) -> Element {
    let mut card = Element {
        shows: choice.face,
        ..Element::new(Role::Region)
    }
    .name(&format!("{} ({pick})", choice.label))
    .width(width)
    .height(height)
    .shrink(0.0)
    .border((color::GOLD, size::ORDER_ITEM_RING))
    .radius(width * ratio::WAY_FACE_RADIUS)
    .passes(true);
    if choice.face.is_none() {
        card = card.background(color::PANEL).child(caption_text(
            choice.label,
            type_style::WAY_CAPTION,
            width,
            1.0,
            true,
        ));
    }
    card
}
