// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil of the Empty Throne {3}{W}{W}
//! Enchantment
//!
//! Whenever you cast an enchantment spell, create a 4/4 white Angel creature token with flying.
// End of the generated card header.
// Phase draft 763fb5718d1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sigil of the Empty Throne
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SigilOfTheEmptyThrone
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&create_tokens(you(), &ANGEL, 1))])
    .card()
    .creating(&[&ANGEL]);
