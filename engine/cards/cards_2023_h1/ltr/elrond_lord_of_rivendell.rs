// Generated from the card store by `just card header`: notes go below the end marker.
//! Elrond, Lord of Rivendell {2}{U}
//! Legendary Creature — Elf Noble, 3/2
//!
//! Whenever Elrond or another creature you control enters, scry 1. If this is the second time this
//! ability has resolved this turn, the Ring tempts you.
// End of the generated card header.
// Provisional (unread 087540060037, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ElrondLordOfRivendell
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        scry(you(), 1),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &ring_tempts(you()),
        ),
    ]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
