// Generated from the card store by `just card header`: notes go below the end marker.
//! Invigorated Rampage {1}{R}
//! Instant
//!
//! Choose one —
//! • Target creature gets +4/+0 and gains trample until end of turn.
//! • Two target creatures each get +2/+0 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread bd5ea15e29ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvigoratedRampage
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(4, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        ),
    ]))])
    .card();
