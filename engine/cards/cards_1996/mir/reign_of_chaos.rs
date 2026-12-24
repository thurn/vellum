// Generated from the card store by `just card header`: notes go below the end marker.
//! Reign of Chaos {2}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Destroy target Plains and target white creature.
//! • Destroy target Island and target blue creature.
// End of the generated card header.
// Provisional (unread fc4b8927720b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReignOfChaos
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(Objects::And(&target(), &nth_target(1))),
            &[
                TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Plains)),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::WHITE),
                    ]),
                ),
            ],
        ),
        Mode::new(
            &destroy(Objects::And(&target(), &nth_target(1))),
            &[
                TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Island)),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
                ),
            ],
        ),
    ]))])
    .card();
