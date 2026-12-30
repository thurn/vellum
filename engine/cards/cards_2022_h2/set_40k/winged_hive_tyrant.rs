// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Hive Tyrant {3}{U}{R}
//! Creature — Tyranid, 4/4
//!
//! Flying, haste
//! The Will of the Hive Mind — Other creatures you control with counters on them have flying and
//! haste.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedHiveTyrant
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_any_counter(),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(
            Keywords::FLYING.union(Keywords::HASTE),
        )],
    })])
    .flavor_words(&[FlavorWord::new(0, "The Will of the Hive Mind")])
    .card();
