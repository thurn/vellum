// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of the Ancestors {2}{W}
//! Enchantment
//!
//! At the beginning of combat on your turn, target creature you control gets +2/+0 and gains
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 1728d6688403, rulings, ui): `just set debt` says what is left to settle.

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
