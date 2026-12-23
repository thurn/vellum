// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Resolve {1}{G}
//! Instant
//!
//! Choose one —
//! • Target creature gets +3/+3 until end of turn.
//! • Destroy target creature with flying.
// End of the generated card header.
// Phase draft 14da4dfec6c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
