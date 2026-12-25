// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobile Garrison {3}
//! Artifact — Vehicle, 3/4
//!
//! Whenever this Vehicle attacks, untap another target artifact or creature you control.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread dd241e5d7459, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MobileGarrison
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )
                .other(),
            )
            .effect(&Effect::Untap(target())),
        Ability::crew(2),
    ])
    .card();
