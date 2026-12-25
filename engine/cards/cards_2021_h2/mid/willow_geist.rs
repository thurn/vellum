// Generated from the card store by `just card header`: notes go below the end marker.
//! Willow Geist {G}
//! Creature — Treefolk Spirit, 1/1
//!
//! Trample
//! Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature.
//! When this creature dies, you gain life equal to its power.
// End of the generated card header.
// Provisional (unread 2f27540bb16e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillowGeist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .card();
