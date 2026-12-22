// Generated from the card store by `just card header`: notes go below the end marker.
//! Lingering Souls {2}{W}
//! Sorcery
//!
//! Create two 1/1 white Spirit creature tokens with flying.
//! Flashback {1}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 93edc98d28e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Lingering Souls
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LingeringSouls
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SPIRIT, 2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&SPIRIT]);
