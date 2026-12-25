// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Brooch {4}
//! Artifact
//!
//! {2}, {T}, Discard your hand: Counter target noncreature spell.
// End of the generated card header.
// Provisional (unread 6d4446f2248c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullBrooch
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::TAP, CostPart::DiscardHand],
    ))
    .target(&TargetSpec::one(
        TargetKind::Spell,
        Filter::Not(&Filter::Types(Types::CREATURE)),
    ))
    .effect(&counter(target()))])
    .card();
