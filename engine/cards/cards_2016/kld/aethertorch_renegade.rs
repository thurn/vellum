// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethertorch Renegade {2}{R}
//! Creature — Human Rogue, 1/2
//!
//! When this creature enters, you get {E}{E}{E}{E} (four energy counters).
//! {T}, Pay {E}{E}: This creature deals 1 damage to target creature.
//! {T}, Pay eight {E}: This creature deals 6 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethertorchRenegade
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 4)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 2),
        ]))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 8),
        ]))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(6)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
