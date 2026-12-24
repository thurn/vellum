// Generated from the card store by `just card header`: notes go below the end marker.
//! Maestros Initiate {2}{B}
//! Creature — Human Citizen, 3/1
//!
//! {4}{U/R}, Exile this card from your graveyard: Draw two cards, then discard a card.
// End of the generated card header.
// Phase draft fdfe0ef313d5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaestrosInitiate
    .abilities(&[Ability::activated(Cost::of(
        mana("{U/R}{4}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&sequence(&[draw(you(), 2), discard(you(), 1)]))])
    .card();
