// Generated from the card store by `just card header`: notes go below the end marker.
//! Fuming Effigy {3}{R}
//! Creature — Spirit, 4/3
//!
//! Whenever one or more cards leave your graveyard, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 2c611f6391dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FumingEffigy
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(1),
    })])
    .card();
