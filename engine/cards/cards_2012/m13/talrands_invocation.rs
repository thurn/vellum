// Generated from the card store by `just card header`: notes go below the end marker.
//! Talrand's Invocation {2}{U}{U}
//! Sorcery
//!
//! Create two 2/2 blue Drake creature tokens with flying.
// End of the generated card header.
// Phase draft abec790785f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Talrand's Invocation
static DRAKE: CardDef = Token::DrakeToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TalrandsInvocation
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &DRAKE, 2))])
    .card()
    .creating(&[&DRAKE]);
