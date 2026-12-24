// Generated from the card store by `just card header`: notes go below the end marker.
//! Oak Street Innkeeper {2}{G}
//! Creature — Elf, 1/2
//!
//! During turns other than yours, tapped creatures you control have hexproof.
// End of the generated card header.
// Provisional (unread 283137e331e5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OakStreetInnkeeper
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Tapped,
        ])),
        condition: Some(Condition::Not(&Condition::TurnOf(Players::You))),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .card();
