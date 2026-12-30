// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Pyromancer {4}{R}
//! Sorcery
//!
//! Discard all the cards in your hand. Add {R} for each card discarded this way, then draw that
//! many cards plus one.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Planeswalk" moves no card: no format has a planar deck.
const WILL: Effect = Effect::vote(
    &["planeswalk", "chaos"],
    &if_else(
        Condition::Compare(Amount::Votes(0), Comparison::MoreThan, Amount::Votes(1)),
        &Effect::Keyword(&KeywordEffect::MayPlaneswalk(Players::You)),
        &Effect::Keyword(&KeywordEffect::ChaosEnsues),
    ),
);

pub static CARD: CardDef = Printed::PathOfThePyromancer
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        add_mana_of_kind(you(), ManaColor::Red, Amount::ThatMany),
        Effect::Draw {
            player: you(),
            count: Amount::Plus(1, &Amount::ThatMany),
        },
        WILL,
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a tied vote ensues chaos after two discards make two mana and three draws",
    )
    .battlefield(P0, &[Card::Mountain; 5])
    .hand(P0, &[Card::PathOfThePyromancer, Card::Forest, Card::Forest])
    .library(P0, &[Card::Island; 4])
    .actions(&[
        ME.casts(Card::PathOfThePyromancer),
        Resolve,
        ME.chooses_number(0),
        THEM.chooses_number(1),
        ME.mana(ManaColor::Red, 2),
        ME.has_cards(Zone::Hand, 3),
        ME.has(Zone::Graveyard, Card::Forest, 2),
    ])];
}
