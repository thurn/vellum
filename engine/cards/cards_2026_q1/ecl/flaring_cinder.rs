// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaring Cinder {1}{U/R}{U/R}
//! Creature — Elemental Sorcerer, 3/2
//!
//! When this creature enters and whenever you cast a spell with mana value 4 or greater, you may
//! discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 4ab698065a51, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = const { Trigger::casts(Players::You, mana_value_at_least(4)) };
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::FlaringCinder
    .abilities(&[Ability::triggered(&EVENT_TRIGGER_1).effect(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
