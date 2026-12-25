// Generated from the card store by `just card header`: notes go below the end marker.
//! Overseer of the Damned {5}{B}{B}
//! Creature — Demon, 5/5
//!
//! Flying
//! When this creature enters, you may destroy target creature.
//! Whenever a nontoken creature an opponent controls dies, create a tapped 2/2 black Zombie
//! creature token.
// End of the generated card header.
// Provisional (unread 65ab708c3342, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Overseer of the Damned
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::EachOpponent),
    ])),
);
static ZOMBIE: CardDef = Token::ZombieTokenB22CreatureZombie.card();

pub static CARD: CardDef = Printed::OverseerOfTheDamned
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&may(you(), &destroy(target()))),
        Ability::triggered(&TRIGGER_0).effect(&create_tapped_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
