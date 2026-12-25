// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitched Mangler {2}{U}
//! Creature — Zombie Horror, 2/3
//!
//! This creature enters tapped.
//! When this creature enters, tap target creature an opponent controls. That creature doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 7a7373f37daf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StitchedMangler
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
    ])
    .card();
