// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethershield Artificer {3}{W}
//! Creature — Dwarf Artificer, 3/3
//!
//! At the beginning of combat on your turn, target artifact creature you control gets +2/+2 and
//! gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy
//! it.)
// End of the generated card header.
// Provisional (unread c435320c580c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethershieldArtificer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
