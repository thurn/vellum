// Generated from the card store by `just card header`: notes go below the end marker.
//! Necropolis Regent {3}{B}{B}{B}
//! Creature — Vampire, 6/5
//!
//! Flying
//! Whenever a creature you control deals combat damage to a player, put that many +1/+1 counters on
//! it.
// End of the generated card header.
// Provisional (unread ce62b473973f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::NecropolisRegent
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&Effect::AddCounters {
        objects: that_card(),
        kind: CounterKind::PlusOne,
        count: Amount::Carried,
    })])
    .card();
