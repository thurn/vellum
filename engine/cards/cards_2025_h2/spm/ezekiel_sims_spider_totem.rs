// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezekiel Sims, Spider-Totem {4}{G}
//! Legendary Creature — Spider Human Advisor, 3/5
//!
//! Reach
//! At the beginning of combat on your turn, target Spider you control gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 80ddd56b5be2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EzekielSimsSpiderTotem
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Spider),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
