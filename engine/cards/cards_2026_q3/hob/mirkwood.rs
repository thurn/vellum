// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
//! {2}{B}{G}, {T}, Sacrifice this land: Put two +1/+1 counters on target Bear, Spider, or Wolf you
//! control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread d72fbb7c4daf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mirkwood
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{B}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Subtype(Subtype::Bear), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Subtype(Subtype::Spider),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[Filter::Subtype(Subtype::Wolf), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
