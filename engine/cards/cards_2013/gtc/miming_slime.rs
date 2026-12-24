// Generated from the card store by `just card header`: notes go below the end marker.
//! Miming Slime {2}{G}
//! Sorcery
//!
//! Create an X/X green Ooze creature token, where X is the greatest power among creatures you
//! control.
// End of the generated card header.
// Provisional (unread 8f7f6ea6ce5d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Miming Slime
use vellum_card::SizedTokens;
static OOZE: CardDef = Token::OozeToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_OOZE: SizedTokens = SizedTokens {
    player: you(),
    token: &OOZE,
    count: Amount::Fixed(1),
    size: Amount::Greatest(
        Stat::Power,
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    ),
};

pub static CARD: CardDef = Printed::MimingSlime
    .abilities(&[Ability::spell()
        .where_x()
        .effect(&Effect::CreateSizedTokens(&SIZED_OOZE))])
    .card()
    .creating(&[&OOZE]);
