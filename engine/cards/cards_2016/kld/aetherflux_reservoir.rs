// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherflux Reservoir {4}
//! Artifact
//!
//! Whenever you cast a spell, you gain 1 life for each spell you've cast this turn.
//! Pay 50 life: This artifact deals 50 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherfluxReservoir
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(50)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(50)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Each trigger counts, as it resolves, every spell cast this turn, its own included.
        Scenario::new("Aetherflux Reservoir counts a spell cast in response")
            .interaction(&[Card::LlanowarElves, Card::LightningBolt])
            .battlefield(
                P0,
                &[Card::AetherfluxReservoir, Card::Forest, Card::Mountain],
            )
            .hand(P0, &[Card::LlanowarElves, Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LlanowarElves),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.life(22),
                Resolve,
                Resolve,
                ME.life(24),
            ]),
    ];
}
