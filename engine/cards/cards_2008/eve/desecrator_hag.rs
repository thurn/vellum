// Generated from the card store by `just card header`: notes go below the end marker.
//! Desecrator Hag {2}{B/G}{B/G}
//! Creature — Hag, 2/2
//!
//! When this creature enters, return to your hand the creature card in your graveyard with the
//! greatest power. If two or more cards are tied for greatest power, you choose one of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARDS: Objects = cards_in(Zone::Graveyard, &Players::You, creature());

pub static CARD: CardDef = Printed::DesecratorHag
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::All(&[
                    creature(),
                    Filter::Stat {
                        stat: Stat::Power,
                        cmp: Comparison::Equal,
                        value: StatValue::Amount(&Amount::Greatest(Stat::Power, &CREATURE_CARDS)),
                    },
                ]),
            ),
            Prompt::new(Purpose::Choose).most(1),
        ),
        return_to_hand(those()),
    ]))])
    .card();
