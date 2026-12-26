// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Buccaneer {R}
//! Creature — Human Pirate, 2/2
//!
//! As an additional cost to cast this spell, reveal a Pirate card from your hand or pay {2}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringBuccaneer
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Pirate))),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .card();
