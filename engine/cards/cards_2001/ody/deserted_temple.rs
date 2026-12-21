// Generated from the card store by `just card header`: notes go below the end marker.
//! Deserted Temple
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Untap target land.
// End of the generated card header.
// Phase draft fb5561801366: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
