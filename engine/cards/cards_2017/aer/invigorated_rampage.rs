// Generated from the card store by `just card header`: notes go below the end marker.
//! Invigorated Rampage {1}{R}
//! Instant
//!
//! Choose one —
//! • Target creature gets +4/+0 and gains trample until end of turn.
//! • Two target creatures each get +2/+0 and gain trample until end of turn.
// End of the generated card header.
// Phase draft bd5ea15e29ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
