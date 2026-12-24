// Generated from the card store by `just card header`: notes go below the end marker.
//! Research Assistant {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! {3}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 89d27ba1a592, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResearchAssistant
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
