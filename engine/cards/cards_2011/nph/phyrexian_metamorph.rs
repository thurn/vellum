// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Metamorph {3}{U/P}
//! Artifact Creature — Phyrexian Shapeshifter, 0/0
//!
//! ({U/P} can be paid with either {U} or 2 life.)
//! You may have this creature enter as a copy of any artifact or creature on the battlefield,
//! except it's an artifact in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianMetamorph
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        Some(ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();
