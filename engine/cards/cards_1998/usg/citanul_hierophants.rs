// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Hierophants {3}{G}
//! Creature — Human Druid, 3/2
//!
//! Creatures you control have "{T}: Add {G}."
// End of the generated card header.
// Phase draft e5da10cf3653: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitanulHierophants
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
