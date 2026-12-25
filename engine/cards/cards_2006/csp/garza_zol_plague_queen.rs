// Generated from the card store by `just card header`: notes go below the end marker.
//! Garza Zol, Plague Queen {4}{U}{B}{R}
//! Legendary Creature — Vampire Noble, 5/5
//!
//! Flying, haste
//! Whenever a creature dealt damage by Garza Zol this turn dies, put a +1/+1 counter on Garza Zol.
//! Whenever Garza Zol deals combat damage to a player, you may draw a card.
// End of the generated card header.
// Provisional (unread 70055b7898f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::GarzaZolPlagueQueen
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
