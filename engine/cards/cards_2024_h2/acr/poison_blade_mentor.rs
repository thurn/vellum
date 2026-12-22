// Generated from the card store by `just card header`: notes go below the end marker.
//! Poison-Blade Mentor {1}{B}
//! Creature — Human Assassin, 2/1
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever this creature attacks, another target Assassin you control gains deathtouch until end
//! of turn.
// End of the generated card header.
// Phase draft e7e4d5c1a196: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonBladeMentor
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Assassin),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))])
    .card();
