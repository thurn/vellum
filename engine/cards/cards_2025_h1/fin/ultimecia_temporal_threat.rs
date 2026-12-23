// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimecia, Temporal Threat {4}{U}{U}
//! Legendary Creature — Human Warlock, 4/4
//!
//! When Ultimecia enters, tap all creatures your opponents control.
//! Whenever a creature you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::UltimeciaTemporalThreat
    .abilities(&[
        when_enters(&Effect::Tap(permanents(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[creature(), yours()])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
