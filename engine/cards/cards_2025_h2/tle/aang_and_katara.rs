// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang and Katara {3}{G}{W}{U}
//! Legendary Creature — Human Avatar Ally, 5/5
//!
//! Whenever Aang and Katara enter or attack, create X 1/1 white Ally creature tokens, where X is
//! the number of tapped artifacts and/or creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aang and Katara
static ALLY: CardDef = Token::AllyToken.card();
static JOINED_EFFECT_1: Effect = create_tokens_arriving(
    you(),
    &ALLY,
    Amount::Count(&permanents(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]),
        Filter::Whose(&Players::You),
        Filter::Tapped,
    ]))),
    Arrival::NONE,
);

pub static CARD: CardDef = Printed::AangAndKatara
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&JOINED_EFFECT_1),
        whenever_attacks(&JOINED_EFFECT_1)
            .in_paragraph_before()
            .where_x(),
    ])
    .card()
    .creating(&[&ALLY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
