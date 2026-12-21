// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Boar {1}{G}
//! Creature — Boar, 2/2
//!
//! Whenever a creature you control with power 4 or greater enters, this creature gets +1/+1 and
//! gains vigilance until end of turn.
// End of the generated card header.
// Phase draft 25f948a96d92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::TerritorialBoar
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
