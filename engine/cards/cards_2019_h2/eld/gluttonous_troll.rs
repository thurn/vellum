// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Troll {2}{B}{G}
//! Creature — Troll, 3/3
//!
//! Trample
//! When this creature enters, create a number of Food tokens equal to the number of opponents you
//! have. (Food tokens are artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! {1}{G}, Sacrifice another nonland permanent: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::GluttonousTroll
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &FOOD,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::sacrifice_another(Filter::Not(&Filter::Types(
                Types::LAND,
            )))],
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
