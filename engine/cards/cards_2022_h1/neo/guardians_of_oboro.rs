// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardians of Oboro {2}{U}
//! Creature — Moonfolk Samurai, 3/4
//!
//! Defender
//! Modified creatures you control can attack as though they didn't have defender. (Equipment, Auras
//! you control, and counters are modifications.)
// End of the generated card header.
// Phase draft 208a2ce72661: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardiansOfOboro
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::rule_change(&attack_despite_defender(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ]),
        },
    ))])
    .card();
