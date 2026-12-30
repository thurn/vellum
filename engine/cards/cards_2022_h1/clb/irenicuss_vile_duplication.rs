// Generated from the card store by `just card header`: notes go below the end marker.
//! Irenicus's Vile Duplication {3}{U}
//! Sorcery
//!
//! Create a token that's a copy of target creature you control, except the token has flying and it
//! isn't legendary.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrenicussVileDuplication
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&create_copy_except(you(), target(), ExceptIx::new(0)))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Token))])])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::FLYING),
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
    ])])
    .card();
