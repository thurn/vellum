// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought-Stalker Warlock {2}{B}
//! Creature — Lizard Warlock, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, choose target opponent. If they lost life this turn, they reveal
//! their hand, you choose a nonland card from it, and they discard that card. Otherwise, they
//! discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ThoughtStalkerWarlock
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&if_else(
        Condition::Compare(
            Amount::Tally(target_player(), Tally::LifeLost, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]),
        &discard(target_player(), 1),
    ))
    .target(&TargetSpec::opponent())])
    .card();
