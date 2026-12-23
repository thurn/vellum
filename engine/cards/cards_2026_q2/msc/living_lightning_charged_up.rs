// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Lightning, Charged Up {4}{R}
//! Legendary Creature — Elemental Hero, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Haste (This creature can attack and {T} as soon as he comes under your control.)
//! At the beginning of combat on your turn, another target creature you control gets +1/+0 and
//! gains haste until end of turn.
// End of the generated card header.
// Phase draft 52f3d956e047: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingLightningChargedUp
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
