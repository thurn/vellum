// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverwing Squadron {5}{W}
//! Creature — Human Knight, */*
//!
//! Flying, vigilance
//! Silverwing Squadron's power and toughness are each equal to the number of creatures you control.
//! Whenever this creature attacks, create a number of 2/2 white Knight creature tokens with
//! vigilance equal to the number of opponents you have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Silverwing Squadron
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::SilverwingSquadron
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        whenever_attacks(&create_tokens_arriving(
            you(),
            &KNIGHT,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
