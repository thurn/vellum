// Generated from the card store by `just card header`: notes go below the end marker.
//! Slayers' Stronghold
//! Land
//!
//! {T}: Add {C}.
//! {R}{W}, {T}: Target creature gets +2/+0 and gains vigilance and haste until end of turn.
// End of the generated card header.
// Phase draft 0d834c4be55d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlayersStronghold
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{R}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
