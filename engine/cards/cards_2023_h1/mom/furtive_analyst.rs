// Generated from the card store by `just card header`: notes go below the end marker.
//! Furtive Analyst {2}{U}
//! Creature — Human Wizard, 1/4
//!
//! Vigilance
//! {2}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread e92cf13ca246, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurtiveAnalyst
    .keywords(Keywords::VIGILANCE)
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
