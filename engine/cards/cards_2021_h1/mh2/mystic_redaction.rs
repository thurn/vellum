// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Redaction {2}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, scry 1.
//! Whenever you discard a card, each opponent mills two cards. (They put the top two cards of their
//! library into their graveyard.)
// End of the generated card header.
// Provisional (unread 90208b04f3bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticRedaction
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&scry(you(), 1)),
        Ability::triggered(&Trigger::discards(Players::You)).effect(&mill(each_opponent(), 2)),
    ])
    .card();
