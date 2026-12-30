// Generated from the card store by `just card header`: notes go below the end marker.
//! Surly Badgersaur {3}{R}
//! Creature — Badger Dinosaur, 3/3
//!
//! Whenever you discard a creature card, put a +1/+1 counter on this creature.
//! Whenever you discard a land card, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
//! Whenever you discard a noncreature, nonland card, this creature fights up to one target creature
//! you don't control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const CREATURE_DISCARDED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::You);
const LAND_DISCARDED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::You);
const OTHER_DISCARDED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Not(&Filter::Types(Types::CREATURE)),
        Filter::Not(&Filter::Types(Types::LAND)),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::SurlyBadgersaur
    .abilities(&[
        Ability::triggered(&CREATURE_DISCARDED).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&LAND_DISCARDED).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(&OTHER_DISCARDED)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&fight(this(), target())),
    ])
    .card()
    .creating(&[&TREASURE]);
