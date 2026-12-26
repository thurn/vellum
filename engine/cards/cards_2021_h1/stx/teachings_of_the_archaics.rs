// Generated from the card store by `just card header`: notes go below the end marker.
//! Teachings of the Archaics {2}{U}
//! Sorcery — Lesson
//!
//! If an opponent has more cards in hand than you, draw two cards. Draw three cards instead if an
//! opponent has at least four more cards in hand than you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));
const LARGEST_OPPOSING_HAND: Amount = Amount::Most(Players::EachOpponent, &YOUR_HAND);

static DRAW_TWO: Effect = if_then(
    Condition::Compare(LARGEST_OPPOSING_HAND, Comparison::MoreThan, YOUR_HAND),
    &draw(you(), 2),
);

pub static CARD: CardDef = Printed::TeachingsOfTheArchaics
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            LARGEST_OPPOSING_HAND,
            Comparison::AtLeast,
            Amount::Plus(4, &YOUR_HAND),
        ),
        &draw(you(), 3),
        &DRAW_TWO,
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEACHINGS: &str = Card::TeachingsOfTheArchaics;
    const LANDS: &[&str] = &[Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Teachings of the Archaics draws three cards when an opponent has four more")
            .battlefield(P0, LANDS)
            .hand(P0, &[TEACHINGS])
            .library(P0, &[Card::Plains; 4])
            .hand(P1, &[Card::Forest; 4])
            .actions(&[ME.casts(TEACHINGS), Resolve, ME.has_cards(Zone::Hand, 3)]),
        Scenario::new("Teachings of the Archaics draws two cards when an opponent has three more")
            .battlefield(P0, LANDS)
            .hand(P0, &[TEACHINGS])
            .library(P0, &[Card::Plains; 4])
            .hand(P1, &[Card::Forest; 3])
            .actions(&[ME.casts(TEACHINGS), Resolve, ME.has_cards(Zone::Hand, 2)]),
        Scenario::new("Teachings of the Archaics draws nothing when no opponent has more cards")
            .battlefield(P0, LANDS)
            .hand(P0, &[TEACHINGS])
            .library(P0, &[Card::Plains; 4])
            .actions(&[ME.casts(TEACHINGS), Resolve, ME.has_cards(Zone::Hand, 0)]),
    ];
}
