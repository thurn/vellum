// Generated from the card store by `just card header`: notes go below the end marker.
//! Secrets of the Dead {2}{U}
//! Enchantment
//!
//! Whenever you cast a spell from your graveyard, draw a card.
// End of the generated card header.
// Provisional (unread 3d1d11e6dbd3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretsOfTheDead
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_from(Players::You, Filter::Any, Zone::Graveyard) },
    )
    .effect(&draw(you(), 1))])
    .card();
