// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Sphinx {3}{U}{U}
//! Creature — Sphinx Rogue, 3/5
//!
//! Flying, vigilance, ward {2}
//! Whenever you commit a crime, surveil 2. This ability triggers only once each turn. (Targeting
//! opponents, anything they control, and/or cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingSphinx
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .triggers_once_each_turn()
            .effect(&surveil(you(), 2)),
    ])
    .card();
