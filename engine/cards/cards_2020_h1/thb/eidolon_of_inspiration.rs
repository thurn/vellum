// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Inspiration {1}{W}{W}
//! Enchantment Creature — Spirit, 2/2
//!
//! At the beginning of combat on your turn, target creature you control gets +2/+0 until end of
//! turn.
// End of the generated card header.
// Phase draft 175607294901: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EidolonOfInspiration
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
