// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraph of the Scales {2}{W}{B}
//! Creature — Angel, 4/3
//!
//! Flying
//! {W}: This creature gains vigilance until end of turn.
//! {B}: This creature gains deathtouch until end of turn.
//! Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with
//! flying.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seraph of the Scales
static SPIRIT: CardDef = Token::SpiritTokenWb.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 2);

pub static CARD: CardDef = Printed::SeraphOfTheScales
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::afterlife(&SPIRITS),
    ])
    .card()
    .creating(&[&SPIRIT]);
