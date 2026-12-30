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
    .flavor_words(&[FlavorWord::last(0, "Will of the Planeswalkers")])
    .card();
