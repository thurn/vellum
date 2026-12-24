// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilisk Gate
//! Land — Gate
//!
//! {T}: Add {C}.
//! {2}, {T}: Target creature gets +X/+X until end of turn, where X is the number of Gates you
//! control. Activate only as a sorcery.
// End of the generated card header.
// Phase draft e4d23c76b06f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasiliskGate
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Gate),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Gate),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
