// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorex, the Tombshell {6}{B}{B}
//! Legendary Creature — Zombie Turtle, 4/4
//!
//! As an additional cost to cast this spell, you may exile any number of creature cards from your
//! graveyard. This spell costs {2} less to cast for each card exiled this way.
//! Deathtouch
//! Whenever Gorex attacks or dies, choose a card at random exiled with Gorex and put that card into
//! its owner's hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorexTheTombshell
    .keywords(Keywords::DEATHTOUCH)
    .casting(&[CastingOption::ReducingExileFromGraveyard {
        filter: creature(),
        less: 2,
    }])
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS.also(&Trigger::DIES)).effect(&sequence(&[
            choose_at_random(exiled_with_this()),
            return_to_hand(those()),
        ])),
    ])
    .card();
