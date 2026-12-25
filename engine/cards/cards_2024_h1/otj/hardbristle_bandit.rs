// Generated from the card store by `just card header`: notes go below the end marker.
//! Hardbristle Bandit {1}{G}
//! Creature — Plant Rogue, 1/1
//!
//! {T}: Add one mana of any color.
//! Whenever you commit a crime, untap this creature. This ability triggers only once each turn.
//! (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardbristleBandit
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .triggers_once_each_turn()
            .effect(&Effect::Untap(this())),
    ])
    .card();
