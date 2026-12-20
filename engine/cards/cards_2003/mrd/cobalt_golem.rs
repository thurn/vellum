// Generated from the card store by `just card header`: notes go below the end marker.
//! Cobalt Golem {4}
//! Artifact Creature — Golem, 2/3
//!
//! {1}{U}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft bfa26b87b5e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
