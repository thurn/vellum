// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Goblin, Revenant {3}{B}{R}
//! Legendary Creature — Goblin Human Villain, 3/3
//!
//! Flying, deathtouch
//! Whenever Green Goblin attacks, discard a card. Then draw a card for each card you've discarded
//! this turn.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenGoblinRevenant
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[whenever_attacks(&sequence(&[
        discard(you(), 1),
        Effect::Draw {
            player: you(),
            count: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
        },
    ]))])
    .card();
