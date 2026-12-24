// Generated from the card store by `just card header`: notes go below the end marker.
//! Warp Core {2}
//! Artifact
//!
//! When this artifact enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! {1}, {T}: Put two charge counters on target Spacecraft. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 3a6f3abfb218, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarpCore
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Spacecraft),
            ))
            .effect(&add_counters(target(), CounterKind::Charge, 2)),
    ])
    .card();
