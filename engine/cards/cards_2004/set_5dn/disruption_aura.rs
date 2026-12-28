// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruption Aura {2}{U}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Enchanted artifact has "At the beginning of your upkeep, sacrifice this artifact unless you pay
//! its mana cost."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptionAura
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::ItsManaCost]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The artifact's controller is asked for its mana cost, {1}, at their upkeep.
        Scenario::new("an artifact under Disruption Aura stays if its mana cost is paid")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Equipment, Card::Mountain])
            .hand(P0, &[Card::DisruptionAura])
            .actions(&[
                ME.casts(Card::DisruptionAura),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                THEM.controls(Prop::Equipment, 1),
                THEM.tapped(Card::Mountain, 1),
            ]),
        Scenario::new(
            "an artifact under Disruption Aura is sacrificed if its mana cost isn't paid",
        )
        .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
        .battlefield(P1, &[Prop::Equipment, Card::Mountain])
        .hand(P0, &[Card::DisruptionAura])
        .actions(&[
            ME.casts(Card::DisruptionAura),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.no(),
            THEM.has(Zone::Graveyard, Prop::Equipment, 1),
            ME.has(Zone::Graveyard, Card::DisruptionAura, 1),
        ]),
    ];
}
