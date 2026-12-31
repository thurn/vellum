// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Sentry {1}
//! Artifact Creature — Soldier, 1/1
//!
//! {1}: Choose target opponent. Regenerate this creature. When it regenerates this way, that player
//! may draw a card.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviSentry
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::opponent())
            .effect(&regenerate_then_for(this(), 1, target_player())),
        Ability::triggered(&Trigger::REFLEXIVE)
            .effect(&may(that_player(), &draw(that_player(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SENTRY: &str = Card::SoldeviSentry;
    const THIRD: Player = Player(P2);

    /// Three players, and mana for a shield for each opponent and to destroy the Sentry twice. The
    /// spare Swamp keeps the game in this step once both have been used.
    const fn among_three(name: &'static str) -> Scenario {
        Scenario::new(name)
            .seats(3)
            .interaction(&[Card::Murder, Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    SENTRY,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Murder, Card::LightningBolt])
            .library(P1, &[Card::Plains])
            .library(P2, &[Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        among_three("the opponent chosen for each activation in turn may draw").actions(&[
            ME.activates(SENTRY, 0),
            ME.targets_player(THIRD),
            Resolve,
            ME.casts(Card::Murder),
            Resolve,
            Resolve,
            THIRD.yes(),
            THIRD.has(Zone::Hand, Card::Island, 1),
            THEM.has(Zone::Hand, Card::Plains, 0),
            ME.activates(SENTRY, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(Card::LightningBolt),
            ME.targets(SENTRY),
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Hand, Card::Plains, 1),
            ME.controls(SENTRY, 1),
        ]),
        // The shield left once the third player's is used is the second player's.
        among_three("each shield lets the opponent chosen for its own activation draw").actions(&[
            ME.activates(SENTRY, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.activates(SENTRY, 0),
            ME.targets_player(THIRD),
            Resolve,
            ME.casts(Card::Murder),
            Resolve,
            ME.chooses_player(THIRD),
            ME.tapped(SENTRY, 1),
            Resolve,
            THIRD.yes(),
            THIRD.has(Zone::Hand, Card::Island, 1),
            THEM.has(Zone::Hand, Card::Plains, 0),
            ME.casts(Card::LightningBolt),
            ME.targets(SENTRY),
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Hand, Card::Plains, 1),
            ME.controls(SENTRY, 1),
        ]),
        // A state-based action destroys the Sentry, so the choice comes before that action.
        among_three("its controller chooses among its shields as damage destroys it").actions(&[
            ME.activates(SENTRY, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.activates(SENTRY, 0),
            ME.targets_player(THIRD),
            Resolve,
            ME.casts(Card::LightningBolt),
            ME.targets(SENTRY),
            Resolve,
            ME.chooses_player(THIRD),
            Resolve,
            THIRD.yes(),
            THIRD.has(Zone::Hand, Card::Island, 1),
            ME.casts(Card::Murder),
            Resolve,
            Resolve,
            THEM.no(),
            THEM.has(Zone::Hand, Card::Plains, 0),
            ME.controls(SENTRY, 1),
        ]),
    ];
}
