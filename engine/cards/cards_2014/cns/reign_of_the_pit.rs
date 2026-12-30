// Generated from the card store by `just card header`: notes go below the end marker.
//! Reign of the Pit {4}{B}{B}
//! Sorcery
//!
//! Each player sacrifices a creature of their choice. Create an X/X black Demon creature token with
//! flying, where X is the total power of the creatures sacrificed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEMON: CardDef = Token::DemonToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::sized_by_x()])
    .card();

/// "Where X is the total power of the creatures sacrificed this way".
static SIZED_DEMON: SizedTokens = SizedTokens {
    player: you(),
    token: &DEMON,
    count: Amount::Fixed(1),
    size: Amount::Power(Objects::Sacrificed),
};

pub static CARD: CardDef = Printed::ReignOfThePit
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_player(), creature(), 1),
        Effect::CreateSizedTokens(&SIZED_DEMON),
    ]))])
    .card()
    .creating(&[&DEMON]);
