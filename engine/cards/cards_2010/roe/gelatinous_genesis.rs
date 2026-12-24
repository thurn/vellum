// Generated from the card store by `just card header`: notes go below the end marker.
//! Gelatinous Genesis {X}{X}{G}
//! Sorcery
//!
//! Create X X/X green Ooze creature tokens.
// End of the generated card header.
// Provisional (unread 7628e85d97c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gelatinous Genesis
use vellum_card::SizedTokens;
static OOZE: CardDef = Token::OozeTokenGXX
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_OOZE: SizedTokens = SizedTokens {
    player: you(),
    token: &OOZE,
    count: Amount::X,
    size: Amount::X,
};

pub static CARD: CardDef = Printed::GelatinousGenesis
    .abilities(&[Ability::spell().effect(&Effect::CreateSizedTokens(&SIZED_OOZE))])
    .card()
    .creating(&[&OOZE]);
