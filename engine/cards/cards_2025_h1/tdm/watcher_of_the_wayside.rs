// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher of the Wayside {3}
//! Artifact Creature — Golem, 3/2
//!
//! When this creature enters, target player mills two cards. You gain 2 life. (To mill two cards, a
//! player puts the top two cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 61f4b2a7b32b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatcherOfTheWayside
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[mill(target_player(), 2), gain_life(you(), 2)]))])
    .card();
