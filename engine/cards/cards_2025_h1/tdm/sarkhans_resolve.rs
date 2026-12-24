// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Resolve {1}{G}
//! Instant
//!
//! Choose one —
//! • Target creature gets +3/+3 until end of turn.
//! • Destroy target creature with flying.
// End of the generated card header.
// Provisional (unread 14da4dfec6c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhansResolve
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            )],
        ),
    ]))])
    .card();
