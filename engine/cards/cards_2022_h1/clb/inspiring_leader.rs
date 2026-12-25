// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Leader {2}{W}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Creature tokens you control get +2/+2."
// End of the generated card header.
// Provisional (unread b6ab6bafa100, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringLeader
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Token,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
