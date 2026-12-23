// Generated from the card store by `just card header`: notes go below the end marker.
//! Balmor, Battlemage Captain {U}{R}
//! Legendary Creature — Bird Wizard, 1/3
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, creatures you control get +1/+0 and gain trample
//! until end of turn.
// End of the generated card header.
// Phase draft 2bfa0088e836: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalmorBattlemageCaptain
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
