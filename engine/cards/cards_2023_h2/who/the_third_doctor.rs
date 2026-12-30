// Generated from the card store by `just card header`: notes go below the end marker.
//! The Third Doctor {2}{G}{U}
//! Legendary Creature — Time Lord Doctor, 2/2
//!
//! Trample
//! The Third Doctor gets +1/+1 for each noncreature token you control.
//! When The Third Doctor enters, create your choice of a Clue token, a Food token, or a Treasure
//! token.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, FOOD, TREASURE};

/// "Noncreature token you control."
const NONCREATURE_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Not(&Filter::Types(Types::CREATURE)),
    Filter::Whose(&Players::You),
    Filter::Token,
]));

pub static CARD: CardDef = Printed::TheThirdDoctor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Count(&NONCREATURE_TOKENS),
                &Amount::Count(&NONCREATURE_TOKENS),
            )],
        }),
        when_enters(&Effect::Choice(ChoiceEffect::CreateOneOf {
            tokens: &[&CLUE, &FOOD, &TREASURE],
        })),
    ])
    .card()
    .creating(&[&CLUE, &FOOD, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOCTOR: &str = Card::TheThirdDoctor;

    /// P0 casts The Third Doctor with mana left to sacrifice what it creates.
    const fn casting_him(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[DOCTOR])
            .library(P0, &[Card::Island; 3])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
    }

    pub const SCENARIOS: &[Scenario] = &[
        casting_him("the Clue he creates draws a card").actions(&[
            ME.casts(DOCTOR),
            Resolve,
            Resolve,
            ME.chooses_token(Token::ClueToken.name),
            ME.activates(Token::ClueToken.name, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
        casting_him("the Food he creates gains 3 life").actions(&[
            ME.casts(DOCTOR),
            Resolve,
            Resolve,
            ME.chooses_token(Token::FoodToken.name),
            ME.activates(Token::FoodToken.name, 0),
            Resolve,
            ME.life(23),
        ]),
    ];
}
