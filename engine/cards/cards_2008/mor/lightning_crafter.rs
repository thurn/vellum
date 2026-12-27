// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Crafter {3}{R}
//! Creature — Goblin Shaman, 3/3
//!
//! Champion a Goblin or Shaman (When this enters, sacrifice it unless you exile another Goblin or
//! Shaman you control. When this leaves the battlefield, that card returns to the battlefield.)
//! {T}: This creature deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningCrafter
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Subtype(Subtype::Shaman),
            ]),
        })),
        Ability::champion_return(),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRAFTER: &str = Card::LightningCrafter;
    const GOBLIN: &str = Card::RagingGoblin;

    pub const SCENARIOS: &[Scenario] = &[
        // Lightning Crafter exiles one of two Goblins and stays. Get Lost destroys it, and the
        // Goblin returns.
        Scenario::new("Lightning Crafter dying returns the Goblin it exiled")
            .interaction(&[Card::GetLost, Card::MoggFanatic])
            .hand(P0, &[CRAFTER, Card::GetLost])
            .battlefield(
                P0,
                &[
                    GOBLIN,
                    Card::MoggFanatic,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(CRAFTER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks(GOBLIN),
                ME.controls(CRAFTER, 1),
                ME.has(Zone::Exile, GOBLIN, 1),
                ME.casts(Card::GetLost),
                ME.targets(CRAFTER),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, CRAFTER, 1),
                ME.has(Zone::Exile, GOBLIN, 0),
                ME.controls(GOBLIN, 1),
            ]),
        // Its controller exiles nothing, so it is sacrificed.
        Scenario::new("Lightning Crafter is sacrificed when its controller declines")
            .hand(P0, &[CRAFTER])
            .battlefield(
                P0,
                &[
                    GOBLIN,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(CRAFTER),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, CRAFTER, 1),
                ME.controls(GOBLIN, 1),
            ]),
    ];
}
