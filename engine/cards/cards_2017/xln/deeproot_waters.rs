// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeproot Waters {2}{U}
//! Enchantment
//!
//! Whenever you cast a Merfolk spell, create a 1/1 blue Merfolk creature token with hexproof. (A
//! creature with hexproof can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread b88677f90df4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deeproot Waters
static MERFOLK: CardDef = Token::MerfolkToken.keywords(Keywords::HEXPROOF).card();

pub static CARD: CardDef = Printed::DeeprootWaters
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Merfolk),
    ))
    .effect(&create_tokens(you(), &MERFOLK, 1))])
    .card()
    .creating(&[&MERFOLK]);
