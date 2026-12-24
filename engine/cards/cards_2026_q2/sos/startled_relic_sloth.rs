// Generated from the card store by `just card header`: notes go below the end marker.
//! Startled Relic Sloth {2}{R}{W}
//! Creature — Sloth Beast, 4/4
//!
//! Trample, lifelink
//! At the beginning of combat on your turn, exile up to one target card from a graveyard.
// End of the generated card header.
// Provisional (unread bf74a996f7ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartledRelicSloth
    .keywords(Keywords::LIFELINK.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile(target())),
    ])
    .card();
