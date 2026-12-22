// Generated from the card store by `just card header`: notes go below the end marker.
//! Triplicate Spirits {4}{W}{W}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Create three 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Phase draft b63865ac7b44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Triplicate Spirits
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TriplicateSpirits
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SPIRIT, 3))])
    .card()
    .creating(&[&SPIRIT]);
