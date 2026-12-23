// Generated from the card store by `just card header`: notes go below the end marker.
//! Suki, Kyoshi Warrior {2}{G/W}{G/W}
//! Legendary Creature — Human Warrior Ally, */4
//!
//! Suki's power is equal to the number of creatures you control.
//! Whenever Suki attacks, create a 1/1 white Ally creature token that's tapped and attacking.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Suki, Kyoshi Warrior
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::SukiKyoshiWarrior
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        whenever_attacks(&create_attacking_tokens(
            you(),
            &ALLY,
            1,
            Players::EachOpponent,
        )),
    ])
    .card()
    .creating(&[&ALLY]);
