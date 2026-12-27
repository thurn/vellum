// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaze Commando {3}{R}{W}
//! Creature — Minotaur Soldier, 5/3
//!
//! Whenever an instant or sorcery spell you control deals damage, create two 1/1 red and white
//! Soldier creature tokens with haste.
// End of the generated card header.
// Provisional (unread c00d32bee8bd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Blaze Commando
use vellum_card::{Dealing, Subject};
static SOLDIER: CardDef = Token::SoldierTokenWr.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::BlazeCommando
    .abilities(&[Ability::triggered(&Trigger::deals_in_all(
        Subject::A(Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
            Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
        ])),
        Dealing::Any,
    ))
    .effect(&create_tokens(you(), &SOLDIER, 2))])
    .card()
    .creating(&[&SOLDIER]);
