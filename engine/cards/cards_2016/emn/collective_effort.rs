// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Effort {1}{W}{W}
//! Sorcery
//!
//! Escalate—Tap an untapped creature you control. (Pay this cost for each mode chosen beyond the
//! first.)
//! Choose one or more —
//! • Destroy target creature with power 4 or greater.
//! • Destroy target enchantment.
//! • Put a +1/+1 counter on each creature target player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveEffort
    .abilities(&[Ability::modal_escalating(
        &Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[creature(), power_at_least(4)]),
                    )],
                ),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
                ),
                Mode::new(
                    &add_counters(
                        permanents_controlled_by(&target_player(), creature()),
                        CounterKind::PlusOne,
                        1,
                    ),
                    &[TargetSpec::player()],
                ),
            ],
        ),
        &CostPart::tap_n(creature(), 1),
    )])
    .card();
