// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom General {3}{W}
//! Creature — Spirit Soldier, 2/3
//!
//! Creature tokens you control get +1/+1.
// End of the generated card header.
// Phase draft 781717107db1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomGeneral
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Token,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
