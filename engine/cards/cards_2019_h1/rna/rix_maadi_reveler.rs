// Generated from the card store by `just card header`: notes go below the end marker.
//! Rix Maadi Reveler {1}{R}
//! Creature — Human Shaman, 2/2
//!
//! Spectacle {2}{B}{R} (You may cast this spell for its spectacle cost rather than its mana cost if
//! an opponent lost life this turn.)
//! When this creature enters, discard a card, then draw a card. If this creature's spectacle cost
//! was paid, instead discard your hand, then draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RixMaadiReveler
    .abilities(&[when_enters(&if_else(
        Condition::Paid(CastingKind::Spectacle),
        &sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 3),
        ]),
        &sequence(&[discard(you(), 1), draw(you(), 1)]),
    ))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Spectacle,
        mana("{2}{B}{R}"),
    )])
    .card();
