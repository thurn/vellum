// Generated from the card store by `just card header`: notes go below the end marker.
//! Traveler's Cloak {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! As this Aura enters, choose a land type.
//! When this Aura enters, draw a card.
//! Enchanted creature has landwalk of the chosen type. (It can't be blocked as long as defending
//! player controls a land of that type.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TravelersCloak
    .grants(&NONBASIC_LANDWALKS)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::LandType)),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::LandType,
                set: false,
            }],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLOAK: &str = Card::TravelersCloak;
    const BEARS: &str = Card::GrizzlyBears;
    const DESERT: &str = Card::Desert;
    const FROG: &str = Card::TurnToFrog;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Traveler's Cloak gives islandwalk and draws a card")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island, BEARS])
            .battlefield(P1, &[Card::Island, Prop::Flier])
            .hand(P0, &[CLOAK])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(CLOAK),
                ME.targets(BEARS),
                Resolve,
                ME.chooses_named("Island"),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        // Ruling: a nonbasic land type can be chosen.
        Scenario::new("Traveler's Cloak gives desertwalk against a defender with a Desert")
            .interaction(&[DESERT])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island, BEARS])
            .battlefield(P1, &[DESERT, Prop::Flier])
            .hand(P0, &[CLOAK])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(CLOAK),
                ME.targets(BEARS),
                Resolve,
                ME.chooses_named("Desert"),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        // Only the defending player's lands count, and nobody there has an Urza's land.
        Scenario::new("Traveler's Cloak of a type the defender lacks can be blocked")
            .interaction(&[DESERT])
            .battlefield(P0, &[Card::Island, Card::Island, DESERT, BEARS])
            .battlefield(P1, &[Card::Island, Prop::Flier])
            .hand(P0, &[CLOAK])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(CLOAK),
                ME.targets(BEARS),
                Resolve,
                ME.chooses_named("Desert"),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                Action::choose(P1, DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        // The landwalk is an ability of the creature, which it loses with the rest.
        Scenario::new("Turn to Frog takes the landwalk that Traveler's Cloak gave")
            .interaction(&[FROG, DESERT])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    BEARS,
                ],
            )
            .battlefield(P1, &[DESERT, Prop::Flier])
            .hand(P0, &[CLOAK, FROG])
            .library(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(CLOAK),
                ME.targets(BEARS),
                Resolve,
                ME.chooses_named("Desert"),
                Resolve,
                ME.casts(FROG),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                Action::choose(P1, DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
    ];
}
