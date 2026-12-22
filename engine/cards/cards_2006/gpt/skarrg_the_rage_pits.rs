// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrg, the Rage Pits
//! Land
//!
//! {T}: Add {C}.
//! {R}{G}, {T}: Target creature gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Phase draft e7c85a3f4129: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkarrgTheRagePits
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
