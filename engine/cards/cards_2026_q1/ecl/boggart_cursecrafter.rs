// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Cursecrafter {B}{R}
//! Creature — Goblin Warlock, 2/3
//!
//! Deathtouch
//! Whenever another Goblin you control dies, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 7b5ebe369854, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BoggartCursecrafter
    .keywords(Keywords::DEATHTOUCH)
    .abilities(
        &[Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        })],
    )
    .card();
