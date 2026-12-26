//! The operands of a choice that separates cards into piles.

use super::Operands;

/// The operands of a [`crate::ChoiceEffect::SeparateObjects`].
pub(super) const fn separated(choice: &crate::ChoiceEffect) -> Operands<'_> {
    let crate::ChoiceEffect::SeparateObjects {
        objects,
        separator,
        chooser,
        ..
    } = choice
    else {
        panic!("asked only of a separation");
    };
    Operands {
        players: Some(separator),
        others: Some(chooser),
        ..Operands::of_objects(objects)
    }
}
