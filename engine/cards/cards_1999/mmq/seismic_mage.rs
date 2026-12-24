// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Mage {3}{R}
//! Creature — Human Spellshaper, 1/1
//!
//! {2}{R}, {T}, Discard a card: Destroy target land.
// End of the generated card header.
// Provisional (unread d304b5d80c01, rulings, ui): `just set debt` says what is left to settle.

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
