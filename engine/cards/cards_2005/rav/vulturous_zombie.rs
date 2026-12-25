// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulturous Zombie {3}{B}{G}
//! Creature — Plant Zombie, 3/3
//!
//! Flying
//! Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread a10d119918b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulturousZombie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                vellum_card::Subject::A(Filter::Any),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
