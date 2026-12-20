// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of the Dragoncaller {4}{R}{R}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell, create a 5/5 red Dragon creature token with
//! flying.
// End of the generated card header.
// Phase draft f7fa2588083f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Rite of the Dragoncaller
static DRAGON: CardDef = Token::DragonTokenR55.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RiteOfTheDragoncaller
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
