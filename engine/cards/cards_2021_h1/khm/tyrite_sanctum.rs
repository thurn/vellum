// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrite Sanctum
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Target legendary creature becomes a God in addition to its other types. Put a +1/+1
//! counter on it.
//! {4}, {T}, Sacrifice this land: Put an indestructible counter on target God.
// End of the generated card header.
// Phase draft 36e13e5260f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyriteSanctum
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::God)],
                    Duration::Indefinite,
                ),
                add_counters(target(), CounterKind::PlusOne, 1),
            ])),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::God),
            ))
            .effect(&add_counters(target(), CounterKind::Indestructible, 1)),
    ])
    .card();
