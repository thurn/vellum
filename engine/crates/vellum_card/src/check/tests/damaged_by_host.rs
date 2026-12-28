//! The checks of "whenever a creature dealt damage by equipped creature this turn dies"
//! ([`Filter::DEALT_DAMAGE_BY_HOST`]) and of the numbers a spell remembers
//! ([`Filter::SpellCastOrdinalThisTurn`]).

use super::*;
use crate::effect::build::lose_life;
use crate::{CastNumber, Subject, TriggerEvent};

const DAMAGED: Subject = Subject::A(Filter::DEALT_DAMAGE_BY_HOST);

/// Only the matcher of a creature that dies knows what the ability's source is attached to.
#[test]
fn only_a_death_trigger_asks_what_the_host_damaged() {
    const DIES: &[Ability] = &[
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, DAMAGED)).effect(&lose_life(you(), 2)),
    ];
    const LEAVES: &[Ability] = &[
        Ability::triggered(&Trigger::of(TriggerEvent::Leaves, DAMAGED))
            .effect(&lose_life(you(), 2)),
    ];
    const ALL: &[Ability] = &[Ability::spell().effect(&destroy(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::DEALT_DAMAGE_BY_HOST,
    }))];
    assert_eq!(checked(DIES), Ok(()));
    assert!(checked(LEAVES).is_err());
    assert!(checked(ALL).is_err());
}

/// A spell remembers its number among all casts and among its caster's, and no other.
#[test]
fn a_trigger_names_only_a_number_that_a_spell_remembers() {
    macro_rules! casts {
        ($number:expr) => {{
            const CASTS: &[Ability] = &[Ability::triggered(&Trigger::of(
                TriggerEvent::Casts,
                Subject::A(Filter::Not(&Filter::SpellCastOrdinalThisTurn($number))),
            ))
            .effect(&lose_life(you(), 2))];
            checked(CASTS)
        }};
    }
    assert_eq!(casts!(CastNumber::InTurn(1)), Ok(()));
    assert_eq!(casts!(CastNumber::ByCaster(1)), Ok(()));
    assert!(casts!(CastNumber::ByCasterAtLeast(2)).is_err());
    assert!(casts!(CastNumber::ByCasterMatching(1)).is_err());
    assert!(casts!(CastNumber::InTurnMatching(1)).is_err());
}
