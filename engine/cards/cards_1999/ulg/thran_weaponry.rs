// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Weaponry {4}
//! Artifact
//!
//! Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! You may choose not to untap this artifact during your untap step.
//! {2}, {T}: All creatures get +2/+2 for as long as this artifact remains tapped.
// End of the generated card header.
// Phase draft 4089bd1ab6f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranWeaponry
    .abilities(&[
        Ability::echo(mana("{4}")),
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(2, 2)],
            Duration::WhileSource(SourceBound::TAPPED),
        )),
    ])
    .card();
