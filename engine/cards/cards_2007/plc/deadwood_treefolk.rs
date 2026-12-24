// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadwood Treefolk {5}{G}
//! Creature — Treefolk, 3/6
//!
//! Vanishing 3 (This creature enters with three time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! When this creature enters or leaves the battlefield, return another target creature card from
//! your graveyard to your hand.
// End of the generated card header.
// Phase draft 3d515e3950a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = return_to_hand(target());

pub static CARD: CardDef = Printed::DeadwoodTreefolk
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
