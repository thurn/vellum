// Generated from the card store by `just card header`: notes go below the end marker.
//! Animal Sanctuary
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Put a +1/+1 counter on target Bird, Cat, Dog, Goat, Ox, or Snake.
// End of the generated card header.
// Provisional (unread fd21e922b483, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnimalSanctuary
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Bird),
                    Filter::Subtype(Subtype::Cat),
                    Filter::Subtype(Subtype::Dog),
                    Filter::Subtype(Subtype::Goat),
                    Filter::Subtype(Subtype::Ox),
                    Filter::Subtype(Subtype::Snake),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
