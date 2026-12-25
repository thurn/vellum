// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipwreck Looter {1}{U}
//! Creature — Human Pirate, 2/1
//!
//! Raid — When this creature enters, if you attacked this turn, you may draw a card. If you do,
//! discard a card.
// End of the generated card header.
// Provisional (unread f487ad07369f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShipwreckLooter
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ]))])
    .card();
