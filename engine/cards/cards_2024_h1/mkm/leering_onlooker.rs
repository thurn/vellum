// Generated from the card store by `just card header`: notes go below the end marker.
//! Leering Onlooker {1}{B}
//! Creature — Vampire, 1/3
//!
//! Flying
//! {2}{B}{B}, Exile this card from your graveyard: Create two tapped 1/1 black Bat creature tokens
//! with flying.
// End of the generated card header.
// Phase draft 8d69c85427de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Leering Onlooker
static BAT: CardDef = Token::BatTokenB11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LeeringOnlooker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&create_tapped_tokens(you(), &BAT, 2))])
    .card()
    .creating(&[&BAT]);
