// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Swindler {4}{B}
//! Creature — Demon Employee, 5/3
//!
//! As long as you've visited an Attraction this turn, this creature has indestructible. (Damage and
//! effects that say "destroy" don't destroy it.)
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSwindler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::AttractionsVisited, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        when_enters(&open_attractions(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWINDLER: &str = Card::SoulSwindler;
    const BOOTH: &str = Card::InformationBooth;
    /// Its enters trigger rolls to visit.
    const CUTTER: &str = Card::LineCutter;
    const MURDER: &str = Card::Murder;
    const SHATTER: &str = Card::Shatter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Soul Swindler survives Murder after a visit")
            .interaction(&[BOOTH, CUTTER, MURDER])
            .battlefield(
                P0,
                &[
                    SWINDLER,
                    BOOTH,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, &[Card::Island, Card::Island])
            .rolls(&[6])
            .hand(P0, &[CUTTER, MURDER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(MURDER),
                ME.targets(SWINDLER),
                Resolve,
                ME.controls(SWINDLER, 1),
            ]),
        Scenario::new("Soul Swindler dies to Murder after a roll that visits nothing")
            .interaction(&[BOOTH, CUTTER, MURDER])
            .battlefield(
                P0,
                &[
                    SWINDLER,
                    BOOTH,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .rolls(&[1])
            .hand(P0, &[CUTTER, MURDER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.casts(MURDER),
                ME.targets(SWINDLER),
                Resolve,
                ME.has(Zone::Graveyard, SWINDLER, 1),
            ]),
        Scenario::new("Soul Swindler stays indestructible after the visited Attraction leaves")
            .interaction(&[BOOTH, CUTTER, MURDER, SHATTER])
            .battlefield(
                P0,
                &[
                    SWINDLER,
                    BOOTH,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, &[Card::Island, Card::Island])
            .rolls(&[6])
            .hand(P0, &[CUTTER, SHATTER, MURDER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(SHATTER),
                Resolve,
                ME.controls(BOOTH, 0),
                ME.casts(MURDER),
                ME.targets(SWINDLER),
                Resolve,
                ME.controls(SWINDLER, 1),
            ]),
        Scenario::new("Soul Swindler loses indestructible on the next turn")
            .interaction(&[BOOTH, CUTTER, MURDER])
            .battlefield(
                P0,
                &[
                    SWINDLER,
                    BOOTH,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Card::Swamp; 3])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .rolls(&[6])
            .hand(P0, &[CUTTER])
            .hand(P1, &[MURDER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(MURDER),
                THEM.targets(SWINDLER),
                Resolve,
                ME.has(Zone::Graveyard, SWINDLER, 1),
            ]),
    ];
}
