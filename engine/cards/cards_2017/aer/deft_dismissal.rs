// Generated from the card store by `just card header`: notes go below the end marker.
//! Deft Dismissal {3}{W}
//! Instant
//!
//! Deft Dismissal deals 3 damage divided as you choose among one, two, or three target attacking or
//! blocking creatures.
// End of the generated card header.
// Provisional (unread b5d77ef88dbe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeftDismissal
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            )
            .range(1, 3),
        )
        .effect(&deal_divided(3))])
    .card();
