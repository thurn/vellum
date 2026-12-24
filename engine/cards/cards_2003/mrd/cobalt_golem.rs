// Generated from the card store by `just card header`: notes go below the end marker.
//! Cobalt Golem {4}
//! Artifact Creature — Golem, 2/3
//!
//! {1}{U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread bfa26b87b5e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CobaltGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
