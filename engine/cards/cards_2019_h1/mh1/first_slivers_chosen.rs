// Generated from the card store by `just card header`: notes go below the end marker.
//! First Sliver's Chosen {4}{W}
//! Creature — Sliver, 3/3
//!
//! Sliver creatures you control have exalted. (Whenever a creature you control attacks alone, it
//! gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
// End of the generated card header.
// Provisional (unread e49eb2527671, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstSliversChosen
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::exalted()])
    .card();
