// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcum's Weathervane {2}
//! Artifact
//!
//! {2}, {T}: Target snow land is no longer snow.
//! {2}, {T}: Target nonsnow basic land becomes snow.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcumsWeathervane
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::SNOW),
            ])))
            .effect(&modify(
                target(),
                &[Modification::RemoveSupertypes(Supertypes::SNOW)],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Not(&Filter::Supertypes(Supertypes::SNOW)),
            ])))
            .effect(&modify(
                target(),
                &[Modification::AddSupertypes(Supertypes::SNOW)],
                Duration::Indefinite,
            )),
    ])
    .card();
