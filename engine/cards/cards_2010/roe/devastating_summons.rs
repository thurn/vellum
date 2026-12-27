// Generated from the card store by `just card header`: notes go below the end marker.
//! Devastating Summons {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice X lands.
//! Create two X/X red Elemental creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static ELEMENTAL: CardDef = Token::ElementalToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static ELEMENTALS: SizedTokens = SizedTokens {
    player: you(),
    token: &ELEMENTAL,
    count: Amount::Fixed(2),
    size: Amount::X,
};
pub static CARD: CardDef = Printed::DevastatingSummons
    .additional_cost(&[CostPart::sacrifice_x(Filter::Types(Types::LAND))])
    .abilities(&[Ability::spell().effect(&Effect::CreateSizedTokens(&ELEMENTALS))])
    .card()
    .creating(&[&ELEMENTAL]);
