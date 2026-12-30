// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderscape Battlemage {2}{R}
//! Creature — Human Wizard, 2/2
//!
//! Kicker {1}{B} and/or {G} (You may pay an additional {1}{B} and/or {G} as you cast this spell.)
//! When this creature enters, if it was kicked with its {1}{B} kicker, target player discards two
//! cards.
//! When this creature enters, if it was kicked with its {G} kicker, destroy target enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderscapeBattlemage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::SecondKicker))
            .target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)))
            .effect(&destroy(target())),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{B}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{G}"),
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
