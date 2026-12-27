// Generated from the card store by `just card header`: notes go below the end marker.
//! Story Circle {1}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a color.
//! {W}: The next time a source of your choice of the chosen color would deal damage to you this
//! turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN: Filter = Filter::Chosen(ChosenKind::Color);

pub static CARD: CardDef = Printed::StoryCircle
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::activated(Cost::mana(mana("{W}")))
            .effect(&prevent_next_damage_from_chosen_source(you(), &CHOSEN)),
    ])
    .card();
