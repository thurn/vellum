// Generated from the card store by `just card header`: notes go below the end marker.
//! Narset's Reversal {U}{U}
//! Instant
//!
//! Copy target instant or sorcery spell, then return it to its owner's hand. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarsetsReversal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&sequence(&[copy_spell(target()), return_to_hand(target())]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
