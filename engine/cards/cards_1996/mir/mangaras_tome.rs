// Generated from the card store by `just card header`: notes go below the end marker.
//! Mangara's Tome {5}
//! Artifact — Book
//!
//! When this artifact enters, search your library for five cards, exile them in a face-down pile,
//! and shuffle that pile. Then shuffle your library.
//! {2}: The next time you would draw a card this turn, instead put the top card of the exiled pile
//! into its owner's hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MangarasTome
    .abilities(&[
        // The search shuffles the library once its cards are exiled.
        when_enters(&Effect::Search {
            player: you(),
            filter: Filter::Any,
            count: Amount::Fixed(5),
            found: Found::ExileFaceDown,
        }),
        // Nobody may look at a shuffled face-down pile, so its top card is any one of its
        // cards at random.
        Ability::activated(Cost::mana(mana("{2}"))).effect(&replace_next_draw(
            you(),
            &sequence(&[
                choose_at_random(exiled_with_this()),
                return_to_hand(those()),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOME: &str = Card::MangarasTome;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a replaced draw takes a card of the pile, so an empty library costs nothing",
    )
    .battlefield(P0, &[Card::Island; 7])
    .hand(P0, &[TOME])
    .library(P0, &[Card::Swamp; 5])
    .library(P1, &[Card::Swamp; 5])
    .actions(&[
        ME.casts(TOME),
        Resolve,
        Resolve,
        ME.has(Zone::Exile, Card::Swamp, 5),
        advance_to(3, TurnStep::Upkeep),
        ME.activates(TOME, 1),
        Resolve,
        advance_to(3, TurnStep::PrecombatMain),
        ME.has(Zone::Hand, Card::Swamp, 1),
        ME.has(Zone::Exile, Card::Swamp, 4),
        ME.life(20),
    ])];
}
