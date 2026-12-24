// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Protege {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! {1}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 46ca6e57c16b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisProtege
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
