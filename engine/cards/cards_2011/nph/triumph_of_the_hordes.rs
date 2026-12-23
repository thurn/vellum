// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumph of the Hordes {2}{G}{G}
//! Sorcery
//!
//! Until end of turn, creatures you control get +1/+1 and gain trample and infect. (Creatures with
//! infect deal damage to creatures in the form of -1/-1 counters and to players in the form of
//! poison counters.)
// End of the generated card header.
// Phase draft 429f7c9e5851: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriumphOfTheHordes
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::INFECT)),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
