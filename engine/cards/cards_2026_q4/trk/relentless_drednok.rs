// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Drednok {B}
//! Artifact Creature — Robot, 1/1
//!
//! Lifelink
//! {2}{B}, Exile this card from your graveyard: You draw a card and lose 1 life.
// End of the generated card header.
// Phase draft 355350187bf9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessDrednok
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .card();
