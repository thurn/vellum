// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartbeat of Spring {2}{G}
//! Enchantment
//!
//! Whenever a player taps a land for mana, that player adds one mana of any type that land
//! produced.
// End of the generated card header.
// Provisional (unread c057287e8d1f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartbeatOfSpring
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::A(land()),
        Added::TypeProduced,
    ))])
    .card();
