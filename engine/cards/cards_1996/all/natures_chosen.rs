// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Chosen {G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! {0}: Untap enchanted creature. Activate only during your turn and only once each turn.
//! Tap enchanted creature: Untap target artifact, creature, or land. Activate only if enchanted
//! creature is white and untapped and only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesChosen
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
        Ability::activated(Cost::mana(ManaCost::NONE))
            .only_if(&Condition::TurnOf(Players::You))
            .once_each_turn()
            .effect(&Effect::Untap(Objects::AttachedTo)),
        Ability::activated(Cost::part(&CostPart::tap_n(
            Filter::OneOf(&Objects::AttachedTo),
            1,
        )))
        .only_if(&Condition::All(&[
            Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::WHITE)),
            Condition::Is(Objects::AttachedTo, untapped()),
        ]))
        .once_each_turn()
        .target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ])))
        .effect(&Effect::Untap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
