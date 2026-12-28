// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarling Targ {4}{R}
//! Creature — Boar, 4/5
//!
//! Trample
//! Whenever you attack, Klingons and Warriors you control get +2/+0 and gain trample until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KLINGONS_AND_WARRIORS: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Klingon),
        Filter::Subtype(Subtype::Warrior),
    ]),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::GnarlingTarg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&modify(
            KLINGONS_AND_WARRIORS,
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
