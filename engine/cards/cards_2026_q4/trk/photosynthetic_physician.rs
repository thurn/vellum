// Generated from the card store by `just card header`: notes go below the end marker.
//! Photosynthetic Physician {4}{G}
//! Creature — Plant Doctor, 5/5
//!
//! Reach
//! {G}, Exile this card from your graveyard: Create a 1/1 red Officer creature token. Activate only
//! as a sorcery.
// End of the generated card header.
// Phase draft 3024020b1203: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Photosynthetic Physician
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::PhotosyntheticPhysician
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::This(CostAction::Exile)]))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&create_tokens(you(), &OFFICER, 1)),
    ])
    .card()
    .creating(&[&OFFICER]);
