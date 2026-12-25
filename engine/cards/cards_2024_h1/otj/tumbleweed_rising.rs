// Generated from the card store by `just card header`: notes go below the end marker.
//! Tumbleweed Rising {1}{G}
//! Sorcery
//!
//! Create an X/X green Elemental creature token, where X is the greatest power among creatures you
//! control.
//! Plot {2}{G} (You may pay {2}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (unread 0f326b04cfb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tumbleweed Rising
use vellum_card::SizedTokens;
static ELEMENTAL: CardDef = Token::ElementalTokenG
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_ELEMENTAL: SizedTokens = SizedTokens {
    player: you(),
    token: &ELEMENTAL,
    count: Amount::Fixed(1),
    size: Amount::Greatest(
        Stat::Power,
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    ),
};

pub static CARD: CardDef = Printed::TumbleweedRising
    .abilities(&[
        Ability::spell()
            .where_x()
            .effect(&Effect::CreateSizedTokens(&SIZED_ELEMENTAL)),
        Ability::plot(mana("{2}{G}")),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
