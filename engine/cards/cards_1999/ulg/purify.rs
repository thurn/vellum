// Generated from the card store by `just card header`: notes go below the end marker.
//! Purify {3}{W}{W}
//! Sorcery
//!
//! Destroy all artifacts and enchantments.
// End of the generated card header.
// Provisional (unread fe84f863339b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Purify
    .abilities(
        &[Ability::spell().effect(&destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]))))],
    )
    .card();
