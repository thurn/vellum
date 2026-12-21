// Generated from the card store by `just card header`: notes go below the end marker.
//! Talrand, Sky Summoner {2}{U}{U}
//! Legendary Creature — Merfolk Wizard, 2/2
//!
//! Whenever you cast an instant or sorcery spell, create a 2/2 blue Drake creature token with
//! flying.
// End of the generated card header.
// Phase draft d3d6ac8b4d6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Talrand, Sky Summoner
static DRAKE: CardDef = Token::DrakeToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TalrandSkySummoner
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&create_tokens(you(), &DRAKE, 1)),
    ])
    .card()
    .creating(&[&DRAKE]);
