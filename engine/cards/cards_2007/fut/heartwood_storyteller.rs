// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartwood Storyteller {1}{G}{G}
//! Creature — Treefolk, 2/3
//!
//! Whenever a player casts a noncreature spell, each of that player's opponents may draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartwoodStoryteller
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, noncreature())).effect(
            &for_each_player(
                Players::EachOther(&Players::ControllerOf(Objects::TriggeredOn)),
                &may(that_player(), &draw(that_player(), 1)),
            ),
        ),
    ])
    .card();
