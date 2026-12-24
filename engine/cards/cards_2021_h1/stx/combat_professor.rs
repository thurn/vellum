// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Professor {3}{W}
//! Creature — Bird Cleric, 2/3
//!
//! Flying
//! At the beginning of combat on your turn, target creature you control gets +1/+0 and gains
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (unread ba30d4ccced5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CombatProfessor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
