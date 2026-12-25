// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhur-Taa Ancient {3}{R}{G}
//! Creature — Beast, 7/5
//!
//! Whenever a player taps a land for mana, that player adds one mana of any type that land
//! produced.
// End of the generated card header.
// Provisional (unread 09631a4a8a3d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhurTaaAncient
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::A(land()),
        Added::TypeProduced,
    ))])
    .card();
