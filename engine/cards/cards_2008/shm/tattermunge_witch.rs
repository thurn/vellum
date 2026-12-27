// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattermunge Witch {1}{R/G}
//! Creature — Goblin Shaman, 2/1
//!
//! {R}{G}: Each blocked creature gets +1/+0 and gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TattermungeWitch
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Blocked,
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
