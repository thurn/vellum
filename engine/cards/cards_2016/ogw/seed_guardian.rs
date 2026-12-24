// Generated from the card store by `just card header`: notes go below the end marker.
//! Seed Guardian {2}{G}{G}
//! Creature — Elemental, 3/4
//!
//! Reach
//! When this creature dies, create an X/X green Elemental creature token, where X is the number of
//! creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread 6814ab1720dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seed Guardian
use vellum_card::SizedTokens;
static ELEMENTAL: CardDef = Token::ElementalTokenG
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_ELEMENTAL: SizedTokens = SizedTokens {
    player: you(),
    token: &ELEMENTAL,
    count: Amount::Fixed(1),
    size: Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::CREATURE),
    )),
};

pub static CARD: CardDef = Printed::SeedGuardian
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .where_x()
        .effect(&Effect::CreateSizedTokens(&SIZED_ELEMENTAL))])
    .card()
    .creating(&[&ELEMENTAL]);
