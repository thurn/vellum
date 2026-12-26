// Generated from the card store by `just card header`: notes go below the end marker.
//! Skywarp Skaab {3}{U}{U}
//! Creature — Zombie Drake, 2/5
//!
//! Flying
//! When this creature enters, you may exile two creature cards from your graveyard. If you do, draw
//! a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywarpSkaab
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        Effect::MayPay {
            player: you(),
            cost: Cost::part(&CostPart::exile(
                2,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )),
        },
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
