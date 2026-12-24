// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Spoils {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards and create a Treasure token. (It's an artifact with "{T}, Sacrifice this token:
//! Add one mana of any color.")
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SeizeTheSpoils
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    use crate::tokens::TREASURE_TOKEN;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Seize the Spoils discards a card, draws two and creates a Treasure")
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::SeizeTheSpoils, Card::Swamp])
                .library(P0, &[Card::Island, Card::Plains, Card::Forest])
                .actions(&[
                    ME.casts(Card::SeizeTheSpoils),
                    ME.has(Zone::Graveyard, Card::Swamp, 1),
                    Resolve,
                    ME.has_cards(Zone::Hand, 2),
                    ME.controls(TREASURE_TOKEN, 1),
                ]),
        ];
}
