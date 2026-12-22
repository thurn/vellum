// Generated from the card store by `just card header`: notes go below the end marker.
//! Ixalli's Keeper {1}{G}
//! Creature — Human Shaman, 2/2
//!
//! {7}{G}, {T}, Sacrifice this creature: Target creature gets +5/+5 and gains trample until end of
//! turn.
// End of the generated card header.
// Phase draft 9ee9a720bc28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IxallisKeeper
    .abilities(&[Ability::activated(Cost::of(
        mana("{7}{G}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[
            Modification::ModifyPt(5, 5),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
