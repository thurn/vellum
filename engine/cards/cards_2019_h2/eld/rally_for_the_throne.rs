// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally for the Throne {2}{W}
//! Instant
//!
//! Create two 1/1 white Human creature tokens.
//! Adamant — If at least three white mana was spent to cast this spell, you gain 1 life for each
//! creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rally for the Throne
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::RallyForTheThrone
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &HUMAN, 2),
        if_then(
            Condition::SpentMana(mana("{W}{W}{W}")),
            &Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card()
    .creating(&[&HUMAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
