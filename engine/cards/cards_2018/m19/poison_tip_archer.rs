// Generated from the card store by `just card header`: notes go below the end marker.
//! Poison-Tip Archer {2}{B}{G}
//! Creature — Elf Archer, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever another creature dies, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread e02000a845e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonTipArcher
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&lose_life(each_opponent(), 1))])
    .card();
