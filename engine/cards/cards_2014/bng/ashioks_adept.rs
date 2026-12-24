// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok's Adept {2}{B}
//! Creature — Human Wizard, 1/3
//!
//! Heroic — Whenever you cast a spell that targets this creature, each opponent discards a card.
// End of the generated card header.
// Phase draft d7864203fe0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshioksAdept
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&discard(each_opponent(), 1)),
    ])
    .card();
