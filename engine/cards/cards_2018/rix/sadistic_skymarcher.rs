// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Skymarcher {2}{B}
//! Creature — Vampire Soldier, 2/2
//!
//! As an additional cost to cast this spell, reveal a Vampire card from your hand or pay {1}.
//! Flying, lifelink
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SadisticSkymarcher
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Vampire))),
        Cost::mana(ManaCost::generic(1)),
    ])])
    .card();
