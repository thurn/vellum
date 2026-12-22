// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminous Angel {4}{W}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! At the beginning of your upkeep, you may create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Phase draft d3657060634a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Luminous Angel
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LuminousAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &create_tokens(you(), &SPIRIT, 1))),
    ])
    .card()
    .creating(&[&SPIRIT]);
