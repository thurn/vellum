// Generated from the card store by `just card header`: notes go below the end marker.
//! Copy Artifact {1}{U}
//! Enchantment
//!
//! You may have this enchantment enter as a copy of any artifact on the battlefield, except it's an
//! enchantment in addition to its other types.
// End of the generated card header.
// Provisional (unread 8e4de5185c4c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopyArtifact
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::ARTIFACT),
        Some(ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(
        Types::ENCHANTMENT,
    )])])
    .card();
