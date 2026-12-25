// Generated from the card store by `just card header`: notes go below the end marker.
//! Growing Dread {G}{U}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, manifest dread. (Look at the top two cards of your library. Put
//! one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it
//! face up any time for its mana cost if it's a creature card.)
//! Whenever you turn a permanent face up, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever you turn a permanent face up": its players are who turned it.
const YOU_TURN_UP: Trigger =
    Trigger::of(TriggerEvent::TurnedFaceUp, Subject::A(Filter::Any)).whose(Players::You);

pub static CARD: CardDef = Printed::GrowingDread
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&manifest_dread(you())),
        Ability::triggered(&YOU_TURN_UP).effect(&add_counters(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
