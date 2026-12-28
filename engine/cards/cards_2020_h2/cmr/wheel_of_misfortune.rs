// Generated from the card store by `just card header`: notes go below the end marker.
//! Wheel of Misfortune {2}{R}
//! Sorcery
//!
//! Each player secretly chooses a number 0 or greater, then all players reveal those numbers
//! simultaneously and determine the highest and lowest numbers revealed this way. Wheel of
//! Misfortune deals damage equal to the highest number to each player who chose that number. Each
//! player who didn't choose the lowest number discards their hand, then draws seven cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WheelOfMisfortune
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::EachPlayerRevealsSecretNumber),
        Effect::DealDamage {
            to: Recipients::Players(Players::WithNumber(NumberRank::Highest)),
            amount: Amount::ThatMany,
        },
        discard_cards(hand_of(&Players::WithNumber(NumberRank::NotLowest))),
        draw(Players::WithNumber(NumberRank::NotLowest), 7),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WHEEL: &str = Card::WheelOfMisfortune;

    const READY: Scenario = Scenario::new("ready")
        .battlefield(P0, &[Card::Mountain; 3])
        .hand(P0, &[WHEEL, Card::Swamp])
        .hand(P1, &[Card::Swamp; 2])
        .library(P0, &[Card::Island; 9])
        .library(P1, &[Card::Island; 9]);

    pub const SCENARIOS: &[Scenario] = &[
        READY
            .titled("The highest number damages its chooser, who alone gets a new hand")
            .actions(&[
                ME.casts(WHEEL),
                Resolve,
                ME.chooses_number(3),
                THEM.chooses_number(2),
                ME.life(17),
                THEM.life(20),
                ME.has(Zone::Hand, Card::Island, 7),
                ME.has_cards(Zone::Hand, 7),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
                THEM.has(Zone::Hand, Card::Swamp, 2),
                THEM.has_cards(Zone::Hand, 2),
            ]),
        READY
            .titled("An opponent with the higher number is the one damaged and given a new hand")
            .actions(&[
                ME.casts(WHEEL),
                Resolve,
                ME.chooses_number(0),
                THEM.chooses_number(4),
                ME.life(20),
                THEM.life(16),
                ME.has_cards(Zone::Hand, 1),
                THEM.has(Zone::Hand, Card::Island, 7),
                THEM.has(Zone::Graveyard, Card::Swamp, 2),
            ]),
        READY
            .titled("Equal numbers are both highest and lowest: all are damaged, none discards")
            .actions(&[
                ME.casts(WHEEL),
                Resolve,
                ME.chooses_number(2),
                THEM.chooses_number(2),
                ME.life(18),
                THEM.life(18),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 2),
            ]),
    ];
}
