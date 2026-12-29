// Generated from the card store by `just card header`: notes go below the end marker.
//! Soaring Stoneglider {2}{W}
//! Creature — Elephant Cleric, 4/3
//!
//! As an additional cost to cast this spell, exile two cards from your graveyard or pay {1}{W}.
//! Flying, vigilance
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoaringStoneglider
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::exile(2, Zone::Graveyard, Filter::Any)),
        Cost::mana(mana("{1}{W}")),
    ])])
    .card();
