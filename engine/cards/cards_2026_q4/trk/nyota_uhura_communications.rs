// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyota Uhura, Communications {2}{U}
//! Legendary Creature — Human Officer, 2/4
//!
//! Hailing Frequencies — As Nyota Uhura enters, choose a number between 0 and 10.
//! Open a Channel — Whenever an opponent casts a spell with mana value equal to the chosen number,
//! you draw a card.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyotaUhuraCommunications
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Choose(
            ChosenKind::Number { min: 0, max: 10 },
            None,
        ))),
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::ChosenNumberIs(&[Stat::ManaValue]),
        ))
        .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Hailing Frequencies"),
        FlavorWord::new(1, "Open a Channel"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent's spell of the chosen mana value draws you a card")
                .hand(P0, &[Card::NyotaUhuraCommunications])
                .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
                .library(P0, &[Card::Plains, Card::Swamp])
                .hand(P1, &[Prop::Removal])
                .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::NyotaUhuraCommunications),
                    Resolve,
                    ME.chooses_number(3),
                    THEM.casts(Prop::Removal),
                    Resolve,
                    ME.has(Zone::Hand, Card::Plains, 1),
                ]),
        ];
}
