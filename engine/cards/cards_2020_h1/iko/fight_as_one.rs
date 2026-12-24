// Generated from the card store by `just card header`: notes go below the end marker.
//! Fight as One {W}
//! Instant
//!
//! Choose one or both —
//! • Target Human creature you control gets +1/+1 and gains indestructible until end of turn.
//! • Target non-Human creature you control gets +1/+1 and gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 6035df075393, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FightAsOne
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Human),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Human)),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
        ],
    ))])
    .card();
