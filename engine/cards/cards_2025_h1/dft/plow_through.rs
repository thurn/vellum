// Generated from the card store by `just card header`: notes go below the end marker.
//! Plow Through {G}
//! Sorcery
//!
//! Choose one —
//! • Target creature you control fights target creature an opponent controls. (Each deals damage
//! equal to its power to the other.)
//! • Destroy target Vehicle.
// End of the generated card header.
// Provisional (unread 22c2cfbe50b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlowThrough
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &fight(target(), nth_target(1)),
            &[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vehicle),
            )],
        ),
    ]))])
    .card();
