// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok's Adept {2}{B}
//! Creature — Human Wizard, 1/3
//!
//! Heroic — Whenever you cast a spell that targets this creature, each opponent discards a card.
// End of the generated card header.
// Provisional (unread d7864203fe0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshioksAdept
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&discard(each_opponent(), 1)),
    ])
    .card();
