// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth Tirel {3}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 4
//!
//! +2: You gain 1 life for each creature you control.
//! −2: Create three 1/1 white Soldier creature tokens.
//! −5: Destroy all other permanents except for lands and tokens.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Elspeth Tirel
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::ElspethTirel
    .abilities(&[
        Ability::loyalty(2).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(creature_you_control())),
        }),
        Ability::loyalty(-2).effect(&create_tokens(you(), &SOLDIER, 3)),
        Ability::loyalty(-5).effect(&destroy(Objects::Other(&permanents(Filter::All(&[
            nonland(),
            Filter::Not(&Filter::Token),
        ]))))),
    ])
    .card()
    .creating(&[&SOLDIER]);
