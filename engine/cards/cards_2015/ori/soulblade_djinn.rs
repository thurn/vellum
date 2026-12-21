// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulblade Djinn {3}{U}{U}
//! Creature — Djinn, 4/3
//!
//! Flying
//! Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 250c172e73c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulbladeDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
