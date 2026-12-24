// Generated from the card store by `just card header`: notes go below the end marker.
//! Manta Riders {U}
//! Creature — Merfolk, 1/1
//!
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread d587b7f3b861, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MantaRiders
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
