// Generated from the card store by `just card header`: notes go below the end marker.
//! Obscuring Haze {2}{G}
//! Instant
//!
//! If you control a commander, you may cast this spell without paying its mana cost.
//! Prevent all damage that would be dealt this turn by creatures your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_COMMANDER: Condition = exists(&permanents(Filter::All(&[
    Filter::Commander,
    Filter::Whose(&Players::You),
])));

static OPPONENT_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::ObscuringHaze
    .casting(&[CastingOption::Alternative {
        condition: Some(&CONTROL_COMMANDER),
        cost: ManaCost::generic(0),
        parts: &[],
    }])
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Permanents(permanents(OPPONENT_CREATURES)),
            prevention: Prevention::All,
            from: None,
            side: PreventSide::By,
            combat_only: false,
            then: None,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
