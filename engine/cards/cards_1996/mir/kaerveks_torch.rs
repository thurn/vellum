// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaervek's Torch {X}{R}
//! Sorcery
//!
//! As long as Kaervek's Torch is on the stack, spells that target it cost {2} more to cast.
//! Kaervek's Torch deals X damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KaerveksTorch
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            targets_this(),
            SpellCost::More(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TORCH: &str = Card::KaerveksTorch;
    const COUNTER: &str = Card::Counterspell;
    const BOLT: &str = Card::LightningBolt;
    const FOUR_ISLANDS: &[&str] = &[Card::Island; 4];

    pub const SCENARIOS: &[Scenario] = &[
        // The Bolt keeps priority with its holder while the Islands are counted.
        Scenario::new("A Counterspell aimed at Kaervek's Torch costs two more")
            .interaction(&[BOLT])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[TORCH, BOLT])
            .battlefield(P1, FOUR_ISLANDS)
            .hand(P1, &[COUNTER])
            .actions(&[
                ME.casts(TORCH),
                ME.x(2),
                ME.targets_player(THEM),
                ME.passes(),
                THEM.casts(COUNTER),
                THEM.tapped(Card::Island, 4),
                Resolve,
                THEM.life(20),
                ME.has(Zone::Graveyard, TORCH, 1),
            ]),
        Scenario::new("Kaervek's Torch makes its own caster's Counterspell cost more too")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[TORCH, COUNTER])
            .actions(&[
                ME.casts(TORCH),
                ME.x(2),
                ME.targets_player(THEM),
                ME.casts(COUNTER),
                ME.tapped(Card::Island, 4),
                THEM.life(20),
            ]),
    ];
}
