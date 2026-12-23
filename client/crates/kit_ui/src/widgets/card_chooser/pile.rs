//! The copies of the choices already picked, and the pile that a press takes one back from.

use kit_base::tokens::{color, ratio, size};
use kit_frame::frame::Role;

use super::{Choice, Panel, caption_text};
use crate::element::{Align, Element, Justify, Position, column, row};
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

/// Where a pile goes, and how far each card in it is from the one under it.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub step: f32,
    /// It lies at the lower left, on the line of the actions.
    pub beside_actions: bool,
}

impl Panel {
    /// The place of a pile of up to `most` cards, each `wide`, under or beside choices `across`
    /// wide in a panel whose content is `stacked` high. A card shows at least `least` points of
    /// its edge, so that each can be pressed.
    pub(super) fn pile_place(
        &self,
        most: u8,
        wide: f32,
        (across, stacked): (f32, f32),
        least: f32,
    ) -> Place {
        let later = f32::from(most.saturating_sub(1)).max(1.0);
        let least = least.min(wide);
        let actions = 2.0 * size::BUTTON_WIDTH + self.gap;
        let left_of_actions = (self.area.width - actions) / 2.0 - self.gap;
        let beside_actions = self.landscape && left_of_actions >= wide + later * least;
        let room = if beside_actions {
            left_of_actions
        } else if self.landscape && stacked > self.area.height {
            self.area.width - across - actions - 2.0 * self.gap
        } else {
            self.area.width
        };
        Place {
            step: (wide * ratio::CHOOSER_PILE_STEP)
                .min((room - wide) / later)
                .max(least),
            beside_actions,
        }
    }

    /// The choices over one line that holds the pile at its left end and the actions in its
    /// middle, as Arena lays them out (sPb-ekv9d1c 1:12:44.0).
    pub(super) fn pile_beside_actions(
        self,
        options: Element,
        pile: Option<Element>,
        actions: impl IntoIterator<Item = Element>,
        tall: f32,
    ) -> Element {
        let mut foot = row()
            .width(self.area.width)
            .height(tall.max(self.button_height))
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
    row()
        .name("picked modes")
        .height(tall)
        .children(picks.enumerate().map(|(i, (choice, take_back))| {
            let mut card = picked_card(choice, wide, tall, i + 1);
            card.role = Role::Button;
            card.style.passes = false;
            if i > 0 {
                card.style.margin[3] = step - wide;
            }
            match take_back {
                Some(press) => card.on_press(press.clone()),
                None => card,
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
