// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of the Ancestors {2}{W}
//! Enchantment
//!
//! At the beginning of combat on your turn, target creature you control gets +2/+0 and gains
//! vigilance until end of turn.
// End of the generated card header.
// Phase draft 1728d6688403: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfTheAncestors
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
