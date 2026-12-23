// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark-Clan Grunt {2}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Sacrifice an artifact: This creature gets +1/+0 and gains first strike until end of turn.
// End of the generated card header.
// Phase draft 4ecb0d4b42d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrarkClanGrunt
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
