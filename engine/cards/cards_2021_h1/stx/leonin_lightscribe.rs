// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Lightscribe {1}{W}
//! Creature — Cat Cleric, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, creatures you control get
//! +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 104479d16675: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninLightscribe
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
