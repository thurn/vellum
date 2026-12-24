// Generated from the card store by `just card header`: notes go below the end marker.
//! Molecular Modifier {2}{R}
//! Creature — Kavu Artificer, 2/2
//!
//! At the beginning of combat on your turn, target creature you control gets +1/+0 and gains first
//! strike until end of turn.
// End of the generated card header.
// Provisional (unread b217e331e872, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MolecularModifier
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
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
