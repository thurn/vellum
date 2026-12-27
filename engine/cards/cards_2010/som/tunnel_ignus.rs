// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunnel Ignus {1}{R}
//! Creature — Elemental, 2/1
//!
//! Whenever a land enters under an opponent's control, if that player had another land enter the
//! battlefield under their control this turn, this creature deals 3 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const THAT_PLAYER: Players = Players::ControllerOf(Objects::TriggeredOn);
const THEIR_LAND: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        land(),
        Filter::Whose(&Players::EachOpponent),
    ])),
);
pub static CARD: CardDef = Printed::TunnelIgnus
    .abilities(&[Ability::triggered(&THEIR_LAND)
        .only_if(&Condition::Compare(
            Amount::Tally(THAT_PLAYER, Tally::LandsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&deal_damage_to(THAT_PLAYER, 3))])
    .card();
