// Generated from the card store by `just card header`: notes go below the end marker.
//! The Holodeck {7}
//! Legendary Artifact
//!
//! Once during each of your turns, you may play a permanent card you own from outside the game or
//! from your graveyard.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheHolodeck
    .abilities(&[Ability::play_from_graveyard_or_outside_each_turn(
        &GraveyardPlay {
            spells: Filter::Types(Types::PERMANENT),
            changed: &[],
        },
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::TheHolodeck;
    const BEARS: &str = Card::GrizzlyBears;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    /// A creature for {0} in hand, so that its controller always has something to decide.
    const THOPTER: &str = Prop::ColorlessCreature;

    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[SELF, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[THOPTER])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("a creature is cast from outside the game, and then nothing more that turn")
            .battlefield(P0, &[SELF, FOREST, FOREST, ISLAND, Card::Plains])
            .battlefield(P1, &[BEARS])
            .sideboard(P0, &[BEARS, BEARS, Prop::Sorcery])
            .graveyard(P0, &[Prop::Vanilla, FOREST])
            .actions(&[
                // Passing, the hand, a creature from each place and the land, but not the sorcery.
                ME.deciding(DecisionKind::Priority, 5),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        BASE.titled(
            "a land played from outside the game is the turn's land and uses the permission",
        )
        .sideboard(P0, &[ISLAND, BEARS])
        .graveyard(P0, &[BEARS])
        .hand(P0, &[THOPTER, FOREST])
        .actions(&[
            ME.plays(ISLAND),
            ME.controls(ISLAND, 2),
            // The Forest in hand would be a second land this turn.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
        BASE.titled("a card played from the graveyard uses the permission for outside the game")
            .sideboard(P0, &[BEARS])
            .graveyard(P0, &[FOREST])
            .actions(&[
                ME.plays(FOREST),
                ME.controls(FOREST, 4),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        BASE.titled("the permission returns on its controller's next turn")
            .sideboard(P0, &[BEARS, BEARS])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 2),
            ]),
    ];
}
