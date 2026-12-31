// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Plague {2}{B}
//! Enchantment — Aura
//!
//! Enchant non-Wall creature you control
//! When this Aura enters, draw a card at the beginning of the next turn's upkeep.
//! Tap enchanted creature: This Aura deals 1 damage to any target. Put a -0/-1 counter on enchanted
//! creature. Activate only if enchanted creature is untapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanPlague
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Not(&Filter::Subtype(Subtype::Wall)),
        ]))),
        when_enters(&delay(2)),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
        Ability::activated(Cost::part(&CostPart::tap_n(
            Filter::OneOf(&Objects::AttachedTo),
            1,
        )))
        .only_if(&Condition::Is(Objects::AttachedTo, untapped()))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            add_counters(Objects::AttachedTo, CounterKind::MinusZeroMinusOne, 1),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
