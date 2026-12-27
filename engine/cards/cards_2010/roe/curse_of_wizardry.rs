// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Wizardry {2}{B}{B}
//! Enchantment
//!
//! As this enchantment enters, choose a color.
//! Whenever a player casts a spell of the chosen color, that player loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfWizardry
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::casts(
            Players::EachPlayer,
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&lose_life(that_player(), 1)),
    ])
    .card();
