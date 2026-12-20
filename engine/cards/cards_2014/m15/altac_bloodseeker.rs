// Generated from the card store by `just card header`: notes go below the end marker.
//! Altac Bloodseeker {1}{R}
//! Creature — Human Berserker, 2/1
//!
//! Whenever a creature an opponent controls dies, this creature gets +2/+0 and gains first strike
//! and haste until end of turn. (It deals combat damage before creatures without first strike, and
//! it can attack and {T} as soon as it comes under your control.)
// End of the generated card header.
// Phase draft 46e3a42fde89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::AltacBloodseeker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE)),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
