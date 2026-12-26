// Generated from the card store by `just card header`: notes go below the end marker.
//! Pirate's Pillage {3}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards and create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PiratesPillage
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &TREASURE, 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pirate's Pillage discards a card, draws two and creates two Treasures")
                .battlefield(P0, &[Card::Mountain; 4])
                .hand(P0, &[Card::PiratesPillage, Card::Swamp])
                .library(P0, &[Card::Island, Card::Plains, Card::Forest])
                .actions(&[
                    ME.casts(Card::PiratesPillage),
                    ME.has(Zone::Graveyard, Card::Swamp, 1),
                    Resolve,
                    ME.has_cards(Zone::Hand, 2),
                    ME.controls(TREASURE_TOKEN, 2),
                ]),
        ];
}
