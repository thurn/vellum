// Generated from the card store by `just card header`: notes go below the end marker.
//! Command Decision {1}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy target creature with power 4 or greater.
//! • Draw a card.
// End of the generated card header.
// Provisional (unread 5b6fd94c305d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandDecision
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            )],
        ),
        Mode::new(&draw(you(), 1), &[]),
    ]))])
    .card();
