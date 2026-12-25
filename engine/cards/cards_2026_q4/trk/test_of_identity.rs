// Generated from the card store by `just card header`: notes go below the end marker.
//! Test of Identity {1}{R}
//! Instant
//!
//! Choose one —
//! • I Am Klingon — Target Klingon gets +1/+1 and gains double strike until end of turn.
//! • I Am Starfleet — Discard a card. If you do, draw two cards.
// End of the generated card header.
// Provisional (unread 2da7c574600a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestOfIdentity
    .abilities(&[Ability::modal(&Modal::choose_one(&[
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
                Filter::Subtype(Subtype::Klingon),
            )],
        )
        .costed(ManaCost::NONE, Some("I Am Klingon")),
        Mode::new(
            &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 2))]),
            &[],
        )
        .costed(ManaCost::NONE, Some("I Am Starfleet")),
    ]))])
    .card();
