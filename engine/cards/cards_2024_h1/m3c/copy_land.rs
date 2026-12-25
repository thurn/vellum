// Generated from the card store by `just card header`: notes go below the end marker.
//! Copy Land {2}{U}
//! Enchantment
//!
//! You may have this enchantment enter as a copy of any land on the battlefield, except it's an
//! enchantment in addition to its other types.
// End of the generated card header.
// Provisional (unread 2f20a9a7bed9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopyLand
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::LAND),
        Some(ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(
        Types::ENCHANTMENT,
    )])])
    .card();
