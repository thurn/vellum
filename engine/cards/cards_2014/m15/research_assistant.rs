// Generated from the card store by `just card header`: notes go below the end marker.
//! Research Assistant {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! {3}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 89d27ba1a592: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResearchAssistant
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
