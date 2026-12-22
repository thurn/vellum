// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Condor {2}{B}{B}
//! Artifact Creature — Bird, 0/0
//!
//! Flying
//! Modular 3 (This creature enters with three +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
//! Whenever another artifact you control enters, target creature an opponent controls gets -1/-1
//! until end of turn.
// End of the generated card header.
// Phase draft beab05dcfabb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ArcboundCondor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::modular(3),
        Ability::modular_dies(),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
