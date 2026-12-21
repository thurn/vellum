// Generated from the card store by `just card header`: notes go below the end marker.
//! Vessel of Ephemera {1}{W}
//! Enchantment
//!
//! {2}{W}, Sacrifice this enchantment: Create two 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Phase draft ba68817c57ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Vessel of Ephemera
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::VesselOfEphemera
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &SPIRIT, 2)),
    ])
    .card()
    .creating(&[&SPIRIT]);
