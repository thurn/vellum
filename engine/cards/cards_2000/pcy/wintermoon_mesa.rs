// Generated from the card store by `just card header`: notes go below the end marker.
//! Wintermoon Mesa
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice this land: Tap two target lands.
// End of the generated card header.
// Provisional (unread 9f6f45b4c8f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WintermoonMesa
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
