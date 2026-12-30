// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Presence {2}{W}
//! Enchantment
//!
//! If a source would deal 4 or more damage to a permanent or player, that source deals 3 damage to
//! that permanent or player instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivinePresence
    .abilities(&[Ability::replacing(&Replacement::limits_damage_to(
        &DamageMatch::ANY,
        3,
    ))])
    .card();
