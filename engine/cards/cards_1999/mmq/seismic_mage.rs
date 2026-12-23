// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Mage {3}{R}
//! Creature — Human Spellshaper, 1/1
//!
//! {2}{R}, {T}, Discard a card: Destroy target land.
// End of the generated card header.
// Phase draft d304b5d80c01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&destroy(target()))])
    .card();
