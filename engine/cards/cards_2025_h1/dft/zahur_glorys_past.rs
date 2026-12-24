// Generated from the card store by `just card header`: notes go below the end marker.
//! Zahur, Glory's Past {W}{B}
//! Legendary Creature — Zombie Cat Warrior, 3/2
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Sacrifice another creature: Surveil 1. Activate only once each turn.
//! Max speed — Whenever a nontoken creature you control dies, create a tapped 2/2 black Zombie
//! creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::ZahurGlorysPast
    .abilities(&[
        Ability::start_your_engines(),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .once_each_turn()
        .effect(&surveil(you(), 1)),
        Ability::max_speed(
            Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Token),
                    yours(),
                ])),
            ))
            .effect(&create_tapped_tokens(you(), &ZOMBIE, 1)),
        ),
    ])
    .card()
    .creating(&[&ZOMBIE]);
