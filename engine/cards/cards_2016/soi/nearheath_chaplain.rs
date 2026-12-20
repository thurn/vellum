// Generated from the card store by `just card header`: notes go below the end marker.
//! Nearheath Chaplain {3}{W}
//! Creature — Human Cleric, 3/1
//!
//! Lifelink
//! {2}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with
//! flying. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 61d813f201dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Nearheath Chaplain
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::NearheathChaplain
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &SPIRIT, 2))])
    .card()
    .creating(&[&SPIRIT]);
