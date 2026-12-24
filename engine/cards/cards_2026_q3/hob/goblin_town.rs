// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin-town
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
//! {2}{B}{R}, {T}, Sacrifice this land: Put two +1/+1 counters on target Goblin or Orc you control.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread b7f78837b671, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTown
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{B}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[Filter::Subtype(Subtype::Orc), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
