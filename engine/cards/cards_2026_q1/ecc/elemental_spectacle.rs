// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Spectacle {5}{G}
//! Sorcery
//!
//! Vivid — Create a number of 5/5 red and green Elemental creature tokens equal to the number of
//! colors among permanents you control. Then you gain life equal to the number of creatures you
//! control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elemental Spectacle
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::ElementalSpectacle
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &ELEMENTAL,
            Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
            Arrival::NONE,
        ),
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
