// Generated from the card store by `just card header`: notes go below the end marker.
//! Dying to Serve {2}{B}
//! Enchantment
//!
//! Whenever you discard one or more cards, create a tapped 2/2 black Zombie creature token. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread cec8d6cda234, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dying to Serve
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::DyingToServe
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched())
            .triggers_once_each_turn()
            .effect(&create_tapped_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
