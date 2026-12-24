// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Inspiration {1}{W}{W}
//! Enchantment Creature — Spirit, 2/2
//!
//! At the beginning of combat on your turn, target creature you control gets +2/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 175607294901, rulings, ui): `just set debt` says what is left to settle.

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
