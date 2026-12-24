// Generated from the card store by `just card header`: notes go below the end marker.
//! Ecologist's Terrarium {2}
//! Artifact
//!
//! When this artifact enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! {2}, {T}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread ad7fab939862, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EcologistsTerrarium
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
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
