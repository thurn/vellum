// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowler, Misguided Mentor {2}{G}
//! Legendary Creature — Human Rogue Villain, 3/3
//!
//! Prowler can't be blocked by creatures with power 2 or less.
//! Whenever Prowler deals combat damage to a player, put a +1/+1 counter on another target creature
//! you control.
// End of the generated card header.
// Phase draft cedfbdbedc0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProwlerMisguidedMentor
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
