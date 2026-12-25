// Generated from the card store by `just card header`: notes go below the end marker.
//! All Will Be One {3}{R}{R}
//! Enchantment
//!
//! Whenever you put one or more counters on a permanent or player, this enchantment deals that much
//! damage to target opponent, creature an opponent controls, or planeswalker an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const THEIR_CREATURE_OR_PLANESWALKER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::AllWillBeOne
    .abilities(&[
        Ability::triggered(&Trigger::counters_put_anywhere(Players::You))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                THEIR_CREATURE_OR_PLANESWALKER,
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
