// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Grappler {2}{R}
//! Creature — Lizard, 3/1
//!
//! {G}: This creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread fe35bc65bfc0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoGrappler
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
