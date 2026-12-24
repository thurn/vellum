// Generated from the card store by `just card header`: notes go below the end marker.
//! Deserted Temple
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Untap target land.
// End of the generated card header.
// Provisional (unread fb5561801366, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertedTemple
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
