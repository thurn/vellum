// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Mechanic {1}{U}
//! Creature — Human Artificer, 2/1
//!
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
//! When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Phase draft 3e2046dbaf56: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Thopter Mechanic
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::ThopterMechanic
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &THOPTER, 1)),
        ])
        .card()
        .creating(&[&THOPTER]);
