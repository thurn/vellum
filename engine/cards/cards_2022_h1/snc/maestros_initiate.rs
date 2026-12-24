// Generated from the card store by `just card header`: notes go below the end marker.
//! Maestros Initiate {2}{B}
//! Creature — Human Citizen, 3/1
//!
//! {4}{U/R}, Exile this card from your graveyard: Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (unread fdfe0ef313d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaestrosInitiate
    .abilities(&[Ability::activated(Cost::of(
        mana("{U/R}{4}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&sequence(&[draw(you(), 2), discard(you(), 1)]))])
    .card();
