// Generated from the card store by `just card header`: notes go below the end marker.
//! Nils, Discipline Enforcer {2}{W}
//! Legendary Creature — Human Cleric, 2/2
//!
//! At the beginning of your end step, for each player, put a +1/+1 counter on up to one target
//! creature that player controls.
//! Each creature with one or more counters on it can't attack you or planeswalkers you control
//! unless its controller pays {X}, where X is the number of counters on that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAX: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackTaxPerCounter,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::NilsDisciplineEnforcer
    .abilities(&[
        Ability::triggered(&const { Trigger::step(TurnStep::End, Players::You) })
            .target(&TargetSpec::permanent(creature()).for_each_player())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::rule_change(&TAX),
    ])
    .card();
