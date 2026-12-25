// Generated from the card store by `just card header`: notes go below the end marker.
//! Flitterwing Nuisance {U}
//! Creature — Faerie Rogue, 2/2
//!
//! Flying
//! This creature enters with a -1/-1 counter on it.
//! {2}{U}, Remove a counter from this creature: Whenever a creature you control deals combat damage
//! to a player or planeswalker this turn, draw a card.
// End of the generated card header.
// Provisional (unread f4436c8c79e6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::FlitterwingNuisance
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::remove_any()]))
            .effect(&grant_trigger(2)),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                Dealing::Combat,
                DealtTo::PlayerOrPlaneswalker,
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
