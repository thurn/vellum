// Generated from the card store by `just card header`: notes go below the end marker.
//! Squee, Goblin Nabob {2}{R}
//! Legendary Creature — Goblin, 1/1
//!
//! At the beginning of your upkeep, you may return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread aac13dddfef6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SqueeGoblinNabob
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
