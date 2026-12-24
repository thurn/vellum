// Generated from the card store by `just card header`: notes go below the end marker.
//! Data, Professor of Humanities {3}{U}
//! Legendary Artifact Creature — Android Scientist, 3/4
//!
//! Seek out — Whenever you draw your second card each turn, create two 1/1 blue Faerie creature
//! tokens with flying.
// End of the generated card header.
// Phase draft 52c204329f10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Data, Professor of Humanities
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::DataProfessorOfHumanities
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &FAERIE, 2)),
        ])
        .flavor_words(&[FlavorWord::new(0, "Seek out")])
        .card()
        .creating(&[&FAERIE]);
