// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone by Sunlight {1}{W}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with power 4 or greater.
//! • Until end of turn, target creature becomes an artifact in addition to its other types and
//! gains indestructible. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread f11438665197, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneBySunlight
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            )],
        ),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::AddTypes(Types::ARTIFACT),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
