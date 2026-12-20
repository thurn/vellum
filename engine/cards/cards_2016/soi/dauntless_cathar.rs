// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Cathar {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! {1}{W}, Exile this card from your graveyard: Create a 1/1 white Spirit creature token with
//! flying. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 38701c087b4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Dauntless Cathar
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DauntlessCathar
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
