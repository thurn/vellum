// Generated from the card store by `just card header`: notes go below the end marker.
//! Starnheim Memento {3}
//! Artifact
//!
//! {T}: Add {W}.
//! {1}{W}, {T}: Target creature gets +1/+1 and gains flying until end of turn. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft fe3fc211886e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarnheimMemento
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
