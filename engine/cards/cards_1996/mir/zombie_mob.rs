// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Mob {2}{B}{B}
//! Creature — Zombie, 2/0
//!
//! This creature enters with a +1/+1 counter on it for each creature card in your graveyard.
//! When this creature enters, exile all creature cards from your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieMob
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        )),
        when_enters(&exile(cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        ))),
    ])
    .card();
