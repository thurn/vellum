// Generated from the card store by `just card header`: notes go below the end marker.
//! Willow Satyr {2}{G}{G}
//! Creature — Satyr, 1/1
//!
//! You may choose not to untap this creature during your untap step.
//! {T}: Gain control of target legendary creature for as long as you control this creature and this
//! creature remains tapped.
// End of the generated card header.
// Phase draft 0fb2940a6046: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillowSatyr
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL_TAPPED),
            )),
    ])
    .card();
