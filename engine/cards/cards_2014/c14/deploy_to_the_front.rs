// Generated from the card store by `just card header`: notes go below the end marker.
//! Deploy to the Front {5}{W}{W}
//! Sorcery
//!
//! Create X 1/1 white Soldier creature tokens, where X is the number of creatures on the
//! battlefield.
// End of the generated card header.
// Provisional (unread 3630a3dd3319, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deploy to the Front
static SOLDIER: CardDef = Token::SoldierTokenW11CreatureSoldier.card();

pub static CARD: CardDef = Printed::DeployToTheFront
    .abilities(&[Ability::spell().where_x().effect(&create_tokens_arriving(
        you(),
        &SOLDIER,
        Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SOLDIER]);
