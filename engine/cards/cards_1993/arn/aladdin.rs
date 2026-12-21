// Generated from the card store by `just card header`: notes go below the end marker.
//! Aladdin {2}{R}{R}
//! Creature — Human Rogue, 1/1
//!
//! {1}{R}{R}, {T}: Gain control of target artifact for as long as you control this creature.
// End of the generated card header.
// Phase draft 022dd94670ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aladdin
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
    ])
    .card();
