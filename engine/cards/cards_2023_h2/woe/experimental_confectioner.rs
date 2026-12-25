// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Confectioner {2}{B}
//! Creature — Human Peasant, 2/3
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Whenever you sacrifice a Food, create a 1/1 black Rat creature token with "This token can't
//! block."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Experimental Confectioner
use crate::tokens::FOOD;
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::ExperimentalConfectioner
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Food)),
                )
            },
        )
        .effect(&create_tokens(you(), &RAT, 1)),
    ])
    .card()
    .creating(&[&FOOD, &RAT]);
