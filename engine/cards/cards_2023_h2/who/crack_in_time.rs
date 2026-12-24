// Generated from the card store by `just card header`: notes go below the end marker.
//! Crack in Time {3}{W}
//! Enchantment
//!
//! Vanishing 3 (This enchantment enters with three time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! When this enchantment enters and at the beginning of your first main phase, exile target
//! creature an opponent controls until this enchantment leaves the battlefield.
// End of the generated card header.
// Phase draft 2cbf55639de7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = exile_until_this_leaves(target());

pub static CARD: CardDef = Printed::CrackInTime
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
