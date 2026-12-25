// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrormade {1}{U}{U}
//! Enchantment
//!
//! You may have this enchantment enter as a copy of any artifact or enchantment on the battlefield.
// End of the generated card header.
// Provisional (unread a0b21cc2b8ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mirrormade
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
        None,
    ))])
    .card();
