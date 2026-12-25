// Generated from the card store by `just card header`: notes go below the end marker.
//! Abomination, Irradiated Brute {2}{G}{G}
//! Legendary Creature — Gamma Villain, 4/4
//!
//! Trample
//! Whenever a Gamma or Villain you control deals combat damage to a player, put that many +1/+1
//! counters on Abomination.
// End of the generated card header.
// Provisional (unread 555ab0752606, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::AbominationIrradiatedBrute
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::AnyOf(&[
            Filter::All(&[
                Filter::Subtype(Subtype::Gamma),
                Filter::Whose(&Players::You),
            ]),
            Filter::All(&[
                Filter::Subtype(Subtype::Villain),
                Filter::Whose(&Players::You),
            ]),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::Carried,
    })])
    .card();
