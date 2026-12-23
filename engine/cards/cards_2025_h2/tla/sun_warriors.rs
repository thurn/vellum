// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun Warriors {2}{R}{W}
//! Creature — Human Warrior Ally, 3/5
//!
//! Firebending X, where X is the number of creatures you control. (Whenever this creature attacks,
//! add X {R}. This mana lasts until end of combat.)
//! {5}: Create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Sun Warriors
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::SunWarriors
    .abilities(&[
        Ability::firebending(&firebending_mana(Amount::Count(&permanents(
            creature_you_control(),
        )))),
        Ability::activated(Cost::mana(mana("{5}"))).effect(&create_tokens(you(), &ALLY, 1)),
    ])
    .card()
    .creating(&[&ALLY]);
