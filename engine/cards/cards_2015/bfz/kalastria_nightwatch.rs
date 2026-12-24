// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalastria Nightwatch {4}{B}
//! Creature — Vampire Warrior Ally, 4/5
//!
//! Whenever you gain life, this creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 38bf6f6a0ae8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KalastriaNightwatch
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
