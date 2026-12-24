// Generated from the card store by `just card header`: notes go below the end marker.
//! Buccaneer's Bravado {1}{R}
//! Instant
//!
//! Choose one —
//! • Target creature gets +1/+1 and gains first strike until end of turn.
//! • Target Pirate gets +1/+1 and gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 29c20cc4e274, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuccaneersBravado
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Pirate),
            )],
        ),
    ]))])
    .card();
