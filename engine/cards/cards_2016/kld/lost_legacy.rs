// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Legacy {1}{B}{B}
//! Sorcery
//!
//! Choose a nonartifact, nonland card name. Search target player's graveyard, hand, and library for
//! any number of cards with that name and exile them. That player shuffles, then draws a card for
//! each card exiled from their hand this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Nonartifact, nonland": neither type.
const NONARTIFACT_NONLAND: Filter = Filter::Not(&Filter::Types(Types::ARTIFACT.union(Types::LAND)));

pub static CARD: CardDef = Printed::LostLegacy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_name_among(you(), &NONARTIFACT_NONLAND),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::Chosen(ChosenKind::CardName),
                Found::ExileCounting { from: Zone::Hand },
            ),
            Effect::Draw {
                player: target_player(),
                count: Amount::ThatMany,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEGACY: &str = Card::LostLegacy;
    const SWAMPS: &[&str] = &[Card::Swamp; 3];

    pub const SCENARIOS: &[Scenario] = &[
        // Copies in all three zones are exiled, and only the one from the hand is replaced.
        Scenario::new("Lost Legacy exiles a name from all three zones and replaces the hand's")
            .battlefield(P0, SWAMPS)
            .hand(P0, &[LEGACY, Card::Island])
            .hand(P1, &[Prop::Instant, Prop::Instant, Prop::Artifact])
            .graveyard(P1, &[Prop::Instant])
            .library(P0, &[Card::Swamp])
            .library(P1, &[Prop::Instant, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(LEGACY),
                ME.targets_player(THEM),
                Resolve,
                ME.names(Prop::Instant),
                ME.picks_up_to(Prop::Instant),
                ME.picks_up_to(Prop::Instant),
                ME.picks_up_to(Prop::Instant),
                ME.picks_up_to(Prop::Instant),
                THEM.has(Zone::Exile, Prop::Instant, 4),
                THEM.has_cards(Zone::Hand, 3),
                THEM.has_cards(Zone::Library, 0),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // The searcher may leave every copy where it is (see CR 701.23b), and then nothing
        // is drawn.
        Scenario::new("Lost Legacy may find none of the cards with the name")
            .battlefield(P0, SWAMPS)
            .hand(P0, &[LEGACY, Card::Island])
            .hand(P1, &[Prop::Instant])
            .library(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(LEGACY),
                ME.targets_player(THEM),
                Resolve,
                ME.names(Prop::Instant),
                ME.done_picking(),
                THEM.has(Zone::Hand, Prop::Instant, 1),
                THEM.has_cards(Zone::Exile, 0),
                THEM.has_cards(Zone::Library, 1),
            ]),
        // Only the targeted opponent is searched and draws.
        Scenario::new("Lost Legacy searches only the targeted one of two opponents")
            .seats(3)
            .battlefield(P0, SWAMPS)
            .hand(P0, &[LEGACY, Card::Island])
            .hand(P1, &[Prop::Instant])
            .hand(P2, &[Prop::Instant])
            .library(P1, &[Card::Swamp])
            .library(P2, &[Card::Swamp])
            .actions(&[
                ME.casts(LEGACY),
                ME.targets_player(Player(P2)),
                Resolve,
                ME.names(Prop::Instant),
                ME.picks_up_to(Prop::Instant),
                Player(P2).has(Zone::Exile, Prop::Instant, 1),
                Player(P2).has(Zone::Hand, Card::Swamp, 1),
                THEM.has(Zone::Hand, Prop::Instant, 1),
                THEM.has_cards(Zone::Library, 1),
            ]),
    ];
}
