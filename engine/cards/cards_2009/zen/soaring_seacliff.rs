// Generated from the card store by `just card header`: notes go below the end marker.
//! Soaring Seacliff
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature gains flying until end of turn.
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft 00076836f37f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoaringSeacliff
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    ])
    .card();
