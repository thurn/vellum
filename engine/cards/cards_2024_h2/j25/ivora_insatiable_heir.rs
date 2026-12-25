// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivora, Insatiable Heir {1}{R}
//! Legendary Creature — Vampire Warrior, 1/1
//!
//! Trample
//! When Ivora enters and whenever it deals combat damage to a player, create a Blood token. (It's
//! an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Whenever you discard a card, put a +1/+1 counter on Ivora.
// End of the generated card header.
// Provisional (unread ef432e85a886, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
const EVENT_TRIGGER_0: Trigger = Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER;
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::IvoraInsatiableHeir
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1).effect(&create_tokens(you(), &BLOOD, 1)),
        Ability::triggered(&Trigger::discards(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&BLOOD]);
