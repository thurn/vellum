// Generated from the card store by `just card header`: notes go below the end marker.
//! Chameleon Blur {3}{G}
//! Instant
//!
//! Prevent all damage that creatures would deal to players this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChameleonBlur
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Players(Players::EachPlayer),
            prevention: Prevention::AllFromSources,
            from: Some(&Filter::Types(Types::CREATURE)),
            side: PreventSide::To,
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
