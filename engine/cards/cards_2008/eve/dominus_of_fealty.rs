// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominus of Fealty {U/R}{U/R}{U/R}{U/R}{U/R}
//! Creature — Spirit Avatar, 4/4
//!
//! Flying
//! At the beginning of your upkeep, you may gain control of target permanent until end of turn. If
//! you do, untap it and it gains haste until end of turn.
// End of the generated card header.
// Provisional (unread c949ace3118f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DominusOfFealty
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&sequence(&[
                may(
                    you(),
                    &modify(target(), &[Modification::Control], Duration::EndOfTurn),
                ),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        Effect::Untap(target()),
                        modify(
                            target(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::EndOfTurn,
                        ),
                    ]),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
