// Generated from the card store by `just card header`: notes go below the end marker.
//! The Monumental Facade
//! Land — Sphere
//!
//! This land enters with two oil counters on it.
//! {T}: Add {C}.
//! {T}, Remove an oil counter from this land: Put an oil counter on target artifact or creature you
//! control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 7a21eb42fe68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMonumentalFacade
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Oil),
        ]))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::Oil, 1)),
    ])
    .card();
