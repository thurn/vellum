// Generated from the card store by `just card header`: notes go below the end marker.
//! Illustrious Historian {1}{R}
//! Creature — Human Shaman, 2/1
//!
//! {5}, Exile this card from your graveyard: Create a tapped 3/2 red and white Spirit creature
//! token.
// End of the generated card header.
// Phase draft d11e90b9b586: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Illustrious Historian
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::IllustriousHistorian
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::This(CostAction::Exile)]))
            .in_graveyard()
            .effect(&create_tapped_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
