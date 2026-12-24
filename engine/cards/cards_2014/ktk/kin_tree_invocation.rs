// Generated from the card store by `just card header`: notes go below the end marker.
//! Kin-Tree Invocation {B}{G}
//! Sorcery
//!
//! Create an X/X black and green Spirit Warrior creature token, where X is the greatest toughness
//! among creatures you control.
// End of the generated card header.
// Provisional (unread 40cfa0cca3d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kin-Tree Invocation
use vellum_card::SizedTokens;
static SPIRIT_WARRIOR: CardDef = Token::SpiritWarriorToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_SPIRIT_WARRIOR: SizedTokens = SizedTokens {
    player: you(),
    token: &SPIRIT_WARRIOR,
    count: Amount::Fixed(1),
    size: Amount::Greatest(
        Stat::Toughness,
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    ),
};

pub static CARD: CardDef = Printed::KinTreeInvocation
    .abilities(&[Ability::spell()
        .where_x()
        .effect(&Effect::CreateSizedTokens(&SIZED_SPIRIT_WARRIOR))])
    .card()
    .creating(&[&SPIRIT_WARRIOR]);
