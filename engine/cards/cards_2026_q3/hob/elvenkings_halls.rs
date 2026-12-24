// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvenking's Halls
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
//! {2}{G}{U}, {T}, Sacrifice this land: Put two +1/+1 counters on target Elf you control. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (unread 2f32edd69e8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenkingsHalls
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{G}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
