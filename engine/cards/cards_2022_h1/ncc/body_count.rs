// Generated from the card store by `just card header`: notes go below the end marker.
//! Body Count {2}{B}
//! Instant
//!
//! Spectacle {B} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! Draw a card for each creature that died under your control this turn.
// End of the generated card header.
// Provisional (unread 5c75551a6e23, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BodyCount
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
    })])
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{B}"))])
    .card();
