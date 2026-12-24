// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark-Clan Grunt {2}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Sacrifice an artifact: This creature gets +1/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 4ecb0d4b42d9, rulings, ui): `just set debt` says what is left to settle.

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
