// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Hierophants {3}{G}
//! Creature — Human Druid, 3/2
//!
//! Creatures you control have "{T}: Add {G}."
// End of the generated card header.
// Provisional (unread e5da10cf3653, rulings, ui): `just set debt` says what is left to settle.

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
