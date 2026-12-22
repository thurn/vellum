// Generated from the card store by `just card header`: notes go below the end marker.
//! Oyobi, Who Split the Heavens {6}{W}
//! Legendary Creature — Spirit, 3/6
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, create a 3/3 white Spirit creature token with
//! flying.
// End of the generated card header.
// Phase draft 6870d07d2199: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Oyobi, Who Split the Heavens
static SPIRIT: CardDef = Token::SpiritTokenW33.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::OyobiWhoSplitTheHeavens
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
