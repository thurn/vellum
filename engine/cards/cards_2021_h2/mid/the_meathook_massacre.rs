// Generated from the card store by `just card header`: notes go below the end marker.
//! The Meathook Massacre {X}{B}{B}
//! Legendary Enchantment
//!
//! When The Meathook Massacre enters, each creature gets -X/-X until end of turn.
//! Whenever a creature you control dies, each opponent loses 1 life.
//! Whenever a creature an opponent controls dies, you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::TheMeathookMassacre
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1)),
        Ability::triggered(&TRIGGER_1).effect(&gain_life(you(), 1)),
    ])
    .card();
