// Generated from the card store by `just card header`: notes go below the end marker.
//! Captured by the Consulate {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature you don't control
//! Enchanted creature can't attack.
//! Whenever an opponent casts a spell, if it has a single target, change the target to enchanted
//! creature if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapturedByTheConsulate
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&yours()),
        ]))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(each_opponent(), Filter::Any))
            .only_if(&Condition::HasSingleTarget(that_card()))
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: that_card(),
                how: TargetChange::ChangeOneTo(Objects::AttachedTo),
            })),
    ])
    .card();
