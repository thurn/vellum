// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonehoof Chieftain {7}{G}
//! Creature — Centaur Warrior, 8/8
//!
//! Trample, indestructible
//! Whenever another creature you control attacks, it gains trample and indestructible until end of
//! turn.
// End of the generated card header.
// Provisional (unread d8316bf7063a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::StonehoofChieftain
    .keywords(Keywords::INDESTRUCTIBLE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::AddKeywords(
            Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
