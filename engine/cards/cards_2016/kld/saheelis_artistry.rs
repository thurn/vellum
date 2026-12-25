// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli's Artistry {4}{U}{U}
//! Sorcery
//!
//! Choose one or both —
//! • Create a token that's a copy of target artifact.
//! • Create a token that's a copy of target creature, except it's an artifact in addition to its
//! other types.
// End of the generated card header.
// Provisional (unread 62dae3bd77cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaheelisArtistry
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &create_copy(you(), target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &create_copy_except(you(), target(), ExceptIx::new(0)),
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();
