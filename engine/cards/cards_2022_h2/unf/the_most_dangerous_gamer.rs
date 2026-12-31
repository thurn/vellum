// Generated from the card store by `just card header`: notes go below the end marker.
//! The Most Dangerous Gamer {2}{B}{G}
//! Legendary Creature — Human Gamer Guest, 2/2
//!
//! Deathtouch
//! Whenever The Most Dangerous Gamer enters or attacks, open an Attraction.
//! Whenever you open an Attraction, put a +1/+1 counter on The Most Dangerous Gamer.
//! Whenever you claim the prize of an Attraction, destroy target permanent.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMostDangerousGamer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
            .effect(&open_attractions(you(), 1)),
        Ability::triggered(&Trigger::opens_attraction(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::claims_prize(Players::You))
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&destroy(target())),
    ])
    .card();
