// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightscape Battlemage {2}{B}
//! Creature — Zombie Wizard, 2/2
//!
//! Kicker {2}{U} and/or {2}{R} (You may pay an additional {2}{U} and/or {2}{R} as you cast this
//! spell.)
//! When this creature enters, if it was kicked with its {2}{U} kicker, return up to two target
//! nonblack creatures to their owners' hands.
//! When this creature enters, if it was kicked with its {2}{R} kicker, destroy target land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightscapeBattlemage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&Filter::Colors(Colors::BLACK))]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::SecondKicker))
            .target(&TargetSpec::permanent(land()))
            .effect(&destroy(target())),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{2}{U}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{2}{R}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
