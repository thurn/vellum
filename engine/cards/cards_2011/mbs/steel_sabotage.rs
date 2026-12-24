// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Sabotage {U}
//! Instant
//!
//! Choose one —
//! • Counter target artifact spell.
//! • Return target artifact to its owner's hand.
// End of the generated card header.
// Provisional (unread 274cfd455848, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelSabotage
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();
