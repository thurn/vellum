// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonebrow, Krosan Hero {3}{R}{G}
//! Legendary Creature — Centaur Warrior, 4/4
//!
//! Trample
//! Whenever a creature you control with trample attacks, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 92aa1512c033, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::TRAMPLE),
    ])),
);

pub static CARD: CardDef = Printed::StonebrowKrosanHero
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
