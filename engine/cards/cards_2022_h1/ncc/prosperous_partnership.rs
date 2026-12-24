// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperous Partnership {1}{R}{W}
//! Enchantment
//!
//! When this enchantment enters, create two 1/1 green and white Citizen creature tokens.
//! Tap three untapped creatures you control: Create a Treasure token.
// End of the generated card header.
// Provisional (unread d0151a108543, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Prosperous Partnership
use crate::tokens::TREASURE;
use vellum_card::cost::{Chosen, Measure};
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::ProsperousPartnership
    .abilities(&[
        when_enters(&create_tokens(you(), &CITIZEN, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE, &CITIZEN]);
