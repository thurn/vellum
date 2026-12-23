// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaster Mage {2}{R}
//! Creature — Human Spellshaper, 2/2
//!
//! {R}, {T}, Discard a card: Destroy target Wall.
// End of the generated card header.
// Phase draft 3cbe34c3f856: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlasterMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Subtype(Subtype::Wall),
    ))
    .effect(&destroy(target()))])
    .card();
