// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mycosynth Gardens
//! Land — Sphere
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! {X}, {T}: This land becomes a copy of target nontoken artifact you control with mana value X.
// End of the generated card header.
// Provisional (unread ec23aeb90037, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMycosynthGardens
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Token),
                    Filter::Whose(&Players::You),
                    mana_value_is_x(),
                ]),
            ))
            .effect(&become_copy(this(), target(), Duration::Indefinite)),
    ])
    .card();
