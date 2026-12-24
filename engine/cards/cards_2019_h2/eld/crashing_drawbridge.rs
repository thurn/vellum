// Generated from the card store by `just card header`: notes go below the end marker.
//! Crashing Drawbridge {2}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {T}: Creatures you control gain haste until end of turn.
// End of the generated card header.
// Provisional (unread e480ca039dee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashingDrawbridge
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    ))])
    .card();
