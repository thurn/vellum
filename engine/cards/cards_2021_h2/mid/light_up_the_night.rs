// Generated from the card store by `just card header`: notes go below the end marker.
//! Light Up the Night {X}{R}
//! Sorcery
//!
//! Light Up the Night deals X damage to any target. It deals X plus 1 damage instead if that target
//! is a creature or planeswalker.
//! Flashback—{3}{R}, Remove X loyalty counters from among planeswalkers you control. If you cast
//! this spell this way, X can't be 0. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightUpTheNight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            ),
            &Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                amount: Amount::Plus(1, &Amount::X),
            },
            &Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                amount: Amount::X,
            },
        ))])
    .casting(&[CastingOption::FlashbackMinX {
        cost: mana("{3}{R}"),
        min_x: 1,
        parts: &[CostPart::remove_counters_among_x(
            CounterKind::Loyalty,
            Filter::Types(Types::PLANESWALKER),
        )],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
