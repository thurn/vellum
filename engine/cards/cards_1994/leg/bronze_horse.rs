// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Horse {7}
//! Artifact Creature — Horse, 4/4
//!
//! Trample
//! As long as you control another creature, prevent all damage that would be dealt to this creature
//! by spells that target it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPELLS_THAT_TARGET_IT: DamageMatch = DamageMatch {
    source: Filter::All(&[Filter::InZone(Zone::Stack), targets_this()]),
    to: Some(Recipients::Permanents(Objects::This)),
    combat: None,
};

pub static CARD: CardDef = Printed::BronzeHorse
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::prevents_damage_matching(
        &SPELLS_THAT_TARGET_IT,
    ))
    .only_if(&exists(&Objects::Other(
        &permanents(creature_you_control()),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAND: &[&str] = &[Card::BronzeHorse, Card::LightningBolt, Card::LightningBolt];

    // The Horse is cast so that it has changed zones, as it has in a game.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("spells that target it deal it no damage")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, HAND)
            .actions(&[
                ME.casts(Card::BronzeHorse),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Card::BronzeHorse),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Card::BronzeHorse),
                Resolve,
                ME.controls(Card::BronzeHorse, 1),
            ]),
        Scenario::new("alone, it takes the damage of spells that target it")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, HAND)
            .actions(&[
                ME.casts(Card::BronzeHorse),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Card::BronzeHorse),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Card::BronzeHorse),
                Resolve,
                ME.controls(Card::BronzeHorse, 0),
            ]),
        Scenario::new("spells that target another creature deal it damage")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::BronzeHorse, Card::GrizzlyBears, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.controls(Card::GrizzlyBears, 0),
            ]),
        Scenario::new("a spell that targets it and another creature damages only the other")
            .interaction(&[Card::ForkedBolt, Card::LlanowarElves])
            .battlefield(
                P0,
                &[
                    Card::BronzeHorse,
                    Card::LlanowarElves,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::ForkedBolt])
            .actions(&[
                ME.casts(Card::ForkedBolt),
                ME.target_count(2),
                ME.targets(Card::BronzeHorse),
                ME.targets(Card::LlanowarElves),
                Resolve,
                ME.controls(Card::LlanowarElves, 0),
            ]),
    ];
}
