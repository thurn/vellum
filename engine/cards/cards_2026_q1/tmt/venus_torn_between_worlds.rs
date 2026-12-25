// Generated from the card store by `just card header`: notes go below the end marker.
//! Venus, Torn Between Worlds {4}{G}
//! Legendary Creature — Mutant Frog Turtle, 5/5
//!
//! Whenever Venus is dealt damage, put that many +1/+1 counters on her. (She must survive the
//! damage to get the counters.)
//! Whenever a creature you control with a counter on it deals combat damage to a player, you may
//! pay {U}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 40e34e916f87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VenusTornBetweenWorlds
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{U}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
