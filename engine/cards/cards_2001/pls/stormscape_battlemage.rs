// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormscape Battlemage {2}{U}
//! Creature — Metathran Wizard, 2/2
//!
//! Kicker {W} and/or {2}{B} (You may pay an additional {W} and/or {2}{B} as you cast this spell.)
//! When this creature enters, if it was kicked with its {W} kicker, you gain 3 life.
//! When this creature enters, if it was kicked with its {2}{B} kicker, destroy target nonblack
//! creature. That creature can't be regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormscapeBattlemage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&gain_life(you(), 3)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::SecondKicker))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ])))
            .effect(&destroy_without_regeneration(target())),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{W}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{2}{B}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();
