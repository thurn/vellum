// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmeadow Nomad {W}
//! Creature — Kithkin Scout, 1/2
//!
//! {W}, Exile this card from your graveyard: Create a 1/1 green and white Kithkin creature token.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft def5a54d2d12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goldmeadow Nomad
static KITHKIN: CardDef = Token::KithkinToken.card();

pub static CARD: CardDef = Printed::GoldmeadowNomad
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::This(CostAction::Exile)]))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&create_tokens(you(), &KITHKIN, 1)),
    ])
    .card()
    .creating(&[&KITHKIN]);
