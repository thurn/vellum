// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska Joins Up {B}{G}
//! Legendary Enchantment
//!
//! When Vraska Joins Up enters, put a deathtouch counter on each creature you control.
//! Whenever a legendary creature you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 657c26159090, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VraskaJoinsUp
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::Deathtouch,
            1,
        )),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
