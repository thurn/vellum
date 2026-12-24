// Generated from the card store by `just card header`: notes go below the end marker.
//! Return to Nature {1}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread 4f8082776f20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnToNature
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            )],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
        ),
    ]))])
    .card();
