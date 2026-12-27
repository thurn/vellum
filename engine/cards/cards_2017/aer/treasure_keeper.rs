// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Keeper {4}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature dies, reveal cards from the top of your library until you reveal a nonland
//! card with mana value 3 or less. You may cast that card without paying its mana cost. Put all
//! revealed cards not cast this way on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasureKeeper
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::RevealUntil {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                mana_value_at_most(3),
            ]),
            then: Some(&Revealed::new(
                PutTo::CastFreeOrBottom,
                LibraryRest::Bottom(LibraryOrder::Random),
            )),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KEEPER: &str = Card::TreasureKeeper;

    /// Treasure Keeper on the battlefield facing a flier with power 3, which kills it as a
    /// blocker.
    const fn dies(title: &'static str) -> Scenario {
        Scenario::new(title)
            .battlefield(P0, &[KEEPER])
            .battlefield(P1, &[Prop::Flier])
    }

    pub const SCENARIOS: &[Scenario] = &[
        dies("Treasure Keeper: a library with no hit goes to the bottom")
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KEEPER),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.has(Zone::Library, Card::Island, 1),
                ME.has(Zone::Library, Card::Forest, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        dies("Treasure Keeper: a declined card goes to the bottom")
            .library(P0, &[Card::Island, Prop::Vanilla, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KEEPER),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.controls(Prop::Vanilla, 0),
                ME.has(Zone::Library, Prop::Vanilla, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        dies("Treasure Keeper: a card with no legal target is not cast")
            .library(P0, &[Card::Island, Prop::Instant, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KEEPER),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.has(Zone::Library, Prop::Instant, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 0),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Treasure Keeper: a spell with a target is cast free")
            .battlefield(P0, &[KEEPER])
            // The blocker dies too, so the spell needs a creature that stays to target.
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .library(P0, &[Card::Island, Prop::Sorcery, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KEEPER),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Sorcery, 1),
                THEM.has(Zone::Library, Prop::Vanilla, 1),
                THEM.life(23),
            ]),
    ];
}
