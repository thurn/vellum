// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Germination {1}{B}{G}
//! Enchantment
//!
//! Whenever a nontoken creature you control dies, create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Golgari Germination
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::GolgariGermination
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Golgari Germination makes a Saproling for each of your creatures that dies, not theirs",
    )
    .interaction(&[Card::WrathOfGod])
    .battlefield(
        P0,
        &[
            Card::GolgariGermination,
            Card::GrizzlyBears,
            Card::GrizzlyBears,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .battlefield(P1, &[Card::GrizzlyBears])
    .hand(P0, &[Card::WrathOfGod])
    .library(P0, &[Card::Island; 2])
    .library(P1, &[Card::Island; 2])
    .actions(&[
        ME.casts(Card::WrathOfGod),
        Resolve,
        Resolve,
        Resolve,
        // Four Plains, the enchantment and two Saprolings.
        ME.has_cards(Zone::Battlefield, 7),
        THEM.has_cards(Zone::Battlefield, 0),
    ])];
}
