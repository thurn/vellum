// Generated from the card store by `just card header`: notes go below the end marker.
//! Decisive Denial {G}{U}
//! Instant
//!
//! Choose one —
//! • Target creature you control fights target creature you don't control. (Each deals damage equal
//! to its power to the other.)
//! • Counter target noncreature spell unless its controller pays {3}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecisiveDenial
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &fight(target(), nth_target(1)),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
            ],
        ),
        Mode::new(
            &unless_its_controller_pays(&counter(target()), ManaCost::generic(3)),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            )],
        ),
    ]))])
    .card();
