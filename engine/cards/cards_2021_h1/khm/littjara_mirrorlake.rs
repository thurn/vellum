// Generated from the card store by `just card header`: notes go below the end marker.
//! Littjara Mirrorlake
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {2}{G}{G}{U}, {T}, Sacrifice this land: Create a token that's a copy of target creature you
//! control, except it enters with an additional +1/+1 counter on it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LittjaraMirrorlake
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(
            mana("{2}{G}{G}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&create_copies_arriving(
            you(),
            target(),
            Amount::Fixed(1),
            None,
            &Arrival {
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                ..Arrival::NONE
            },
        )),
    ])
    .card();
