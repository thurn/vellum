// Generated from the card store by `just card header`: notes go below the end marker.
//! Scouring Swarm {1}{B}{G}
//! Creature — Insect, 1/1
//!
//! Flying
//! Whenever you sacrifice a land, create a tapped token that's a copy of this creature if seven or
//! more land cards are in your graveyard. Otherwise, create a tapped 1/1 black Insect creature
//! token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Scouring Swarm
static INSECT: CardDef = Token::InsectToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ScouringSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::You,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&if_else(
        Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::LAND),
            )),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ),
        &create_copies_arriving(you(), this(), Amount::Fixed(1), None, &Arrival::TAPPED),
        &create_tapped_tokens(you(), &INSECT, 1),
    ))])
    .card()
    .creating(&[&INSECT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
