// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomsday Excruciator {B}{B}{B}{B}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! When this creature enters, if it was cast, each player exiles all but the bottom six cards of
//! their library face down.
//! At the beginning of your upkeep, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// All but the bottom six cards of the library of the player the instruction is for.
const ALL_BUT_SIX: Objects = Objects::LibraryTop {
    players: &Players::ThatPlayer,
    count: &Amount::Difference(
        &Amount::Count(&library_of(&Players::ThatPlayer)),
        &Amount::Fixed(6),
    ),
};

pub static CARD: CardDef = Printed::DoomsdayExcruciator
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&for_each_player(
            each_player(),
            &Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                ALL_BUT_SIX,
            ))),
        ))
        .only_if(&Condition::WasCast(Objects::This)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXCRUCIATOR: &str = Card::DoomsdayExcruciator;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Doomsday Excruciator taken as a spell was still cast when it left before resolving",
    )
    .interaction(&[Card::Aethersnatch, Card::Murder])
    .battlefield(P0, &[Card::Swamp; 9])
    .battlefield(P1, &[Card::Island; 6])
    .hand(P0, &[EXCRUCIATOR, Card::Murder])
    .hand(P1, &[Card::Aethersnatch])
    .library(P0, &[Card::Forest; 8])
    .library(P1, &[Card::Forest; 8])
    .actions(&[
        ME.casts(EXCRUCIATOR),
        THEM.casts(Card::Aethersnatch),
        Resolve,
        ME.casts(Card::Murder),
        Resolve,
        Resolve,
        ME.has(Zone::Library, Card::Forest, 6),
        THEM.has(Zone::Library, Card::Forest, 6),
    ])];
}
