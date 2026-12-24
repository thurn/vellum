// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Arsonist {2}{R}
//! Creature — Human Soldier, 1/1
//!
//! {1}, Sacrifice two lands: Destroy target land.
// End of the generated card header.
// Provisional (unread 92c366b25109, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonArsonist
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_n(Filter::Types(Types::LAND), 2)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&destroy(target()))])
    .card();
