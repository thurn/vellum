// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvage Drone {U}
//! Creature — Eldrazi Drone, 1/1
//!
//! Devoid (This card has no color.)
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
//! When this creature dies, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Provisional (unread 5b867edd8011, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvageDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::INGEST,
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .card();
