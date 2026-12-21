// Generated from the card store by `just card header`: notes go below the end marker.
//! Ecologist's Terrarium {2}
//! Artifact
//!
//! When this artifact enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! {2}, {T}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft ad7fab939862: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
