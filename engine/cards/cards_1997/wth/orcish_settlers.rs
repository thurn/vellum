// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Settlers {1}{R}
//! Creature — Orc, 1/1
//!
//! {X}{X}{R}, {T}, Sacrifice this creature: Destroy X target lands.
// End of the generated card header.
// Provisional (unread fb6db012873a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishSettlers
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{X}{R}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::exactly_x(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&destroy(target()))])
    .card();
