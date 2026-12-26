// Generated from the card store by `just card header`: notes go below the end marker.
//! Garna, the Bloodflame {3}{B}{R}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Flash
//! When Garna enters, return to your hand all creature cards in your graveyard that were put there
//! from anywhere this turn.
//! Other creatures you control have haste.
// End of the generated card header.
// Provisional (unread f08bb2f70731, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarnaTheBloodflame
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&return_to_hand(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::PutIntoGraveyardThisTurn { from: None },
            ]),
        ))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .card();
