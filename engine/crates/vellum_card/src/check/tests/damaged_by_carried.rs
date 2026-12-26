//! The checks of "whenever a creature dealt damage by that creature dies this turn"
//! ([`Filter::DEALT_DAMAGE_BY_CARRIED`]).

use super::*;
use crate::effect::build::{grant_trigger, lose_life};
use crate::{Subject, TriggerEvent};

const DAMAGED: Subject = Subject::A(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::DEALT_DAMAGE_BY_CARRIED,
]));
const DIES: Trigger = Trigger::of(TriggerEvent::Dies, DAMAGED);
const LASTING: Ability =
    Ability::triggered(&DIES.until(Duration::EndOfTurn)).effect(&lose_life(you(), 2));
const AIMED: Ability = Ability::spell().targeting(&[TargetSpec::creature()]);

/// Only a delayed ability that carries the creature and lasts the turn can ask it, and only of a
/// creature that dies.
#[test]
fn only_a_delayed_death_trigger_asks_what_a_carried_creature_damaged() {
    const LEAVES: Trigger = Trigger::of(TriggerEvent::Leaves, DAMAGED);
    const CARRIES: &[Ability] = &[AIMED.effect(&delay_with(1, target())), LASTING];
    const GRANTS: &[Ability] = &[AIMED.effect(&grant_trigger(1)), LASTING];
    const STANDING: &[Ability] = &[Ability::triggered(&DIES).effect(&lose_life(you(), 2))];
    const DEPARTS: &[Ability] = &[
        AIMED.effect(&delay_with(1, target())),
        Ability::triggered(&LEAVES.until(Duration::EndOfTurn)).effect(&lose_life(you(), 2)),
    ];
    // No resolution reads it either: "destroy each creature dealt damage by that creature".
    const ALL: &[Ability] = &[Ability::spell().effect(&destroy(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::DEALT_DAMAGE_BY_CARRIED,
    }))];
    assert_eq!(checked(CARRIES), Ok(()));
    assert!(checked(GRANTS).is_err());
    assert!(checked(STANDING).is_err());
    assert!(checked(DEPARTS).is_err());
    assert!(checked(ALL).is_err());
}
