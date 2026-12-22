// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod's Battle Gear {2}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {2}, {T}: Target creature you control gets +2/-2 for as long as this artifact remains tapped.
// End of the generated card header.
// Phase draft 1be37512e97e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshnodsBattleGear
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, -2)],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
