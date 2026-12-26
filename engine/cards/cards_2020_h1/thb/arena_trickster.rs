// Generated from the card store by `just card header`: notes go below the end marker.
//! Arena Trickster {3}{R}
//! Creature — Human Shaman, 3/3
//!
//! Whenever you cast your first spell during each opponent's turn, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArenaTrickster
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
