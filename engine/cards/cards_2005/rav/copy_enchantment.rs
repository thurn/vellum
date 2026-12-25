// Generated from the card store by `just card header`: notes go below the end marker.
//! Copy Enchantment {2}{U}
//! Enchantment
//!
//! You may have this enchantment enter as a copy of any enchantment on the battlefield.
// End of the generated card header.
// Provisional (unread 4a935a999b2b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopyEnchantment
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::ENCHANTMENT),
        None,
    ))])
    .card();
