// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Sage {2}{U}
//! Creature — Human Wizard, 0/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft a55cb6796191: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontlineSage
    .abilities(&[
        Ability::exalted(),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
