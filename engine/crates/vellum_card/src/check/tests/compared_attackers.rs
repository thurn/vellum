//! Which "creatures ... can't attack" of a permanent may compare a stat with an amount, and which
//! instruction may name "creatures with power greater than" a target's.

use super::*;
use crate::effect::build::{destroy, hand_of, permanents, target};
use crate::effect::{Amount, Comparison};
use crate::filter::{Filter, Stat, StatValue};
use crate::{Governed, Players, RuleChange, When};

static HAND: Amount = Amount::Count(&hand_of(&Players::You));

const fn ban(players: Players, filter: Filter) -> RuleChange {
    RuleChange {
        players,
        what: Governed::Attack(permanents(filter)),
        when: When::Never,
    }
}

const fn power(cmp: Comparison) -> Filter {
    Filter::stat(Stat::Power, cmp, StatValue::Amount(&HAND))
}

/// Only the reader of a ban made by a permanent, for its controller, counts the amount.
#[test]
fn a_permanents_ban_on_attacking_compares_power_with_an_amount() {
    static GREATER: RuleChange = ban(Players::You, power(Comparison::MoreThan));
    static EQUAL: RuleChange = ban(Players::You, power(Comparison::Equal));
    static OPPONENTS: RuleChange = ban(Players::EachOpponent, power(Comparison::MoreThan));
    static TWICE: RuleChange = ban(
        Players::You,
        Filter::All(&[power(Comparison::MoreThan), power(Comparison::AtMost)]),
    );
    static ALLOWED: [Ability; 1] = [Ability::rule_change(&GREATER)];
    static EXACT: [Ability; 1] = [Ability::rule_change(&EQUAL)];
    static OF_OPPONENTS: [Ability; 1] = [Ability::rule_change(&OPPONENTS)];
    static TWO: [Ability; 1] = [Ability::rule_change(&TWICE)];
    assert_eq!(checked(&ALLOWED), Ok(()));
    assert!(matches!(checked(&EXACT), Err(Malformed::StatValue(_))));
    assert!(matches!(
        checked(&OF_OPPONENTS),
        Err(Malformed::StatValue(_))
    ));
    assert_eq!(checked(&TWO), Err(Malformed::TwoStatValues));
}

/// "Destroy all creatures with power greater than target creature's power" reads the target as the
/// ability resolves. A target chosen by that comparison would need the other target's power as
/// targets are chosen, and an ability with no target has no such power.
#[test]
fn only_a_resolving_instruction_compares_power_with_a_targets() {
    const STRONGER: Filter = Filter::stat(
        Stat::Power,
        Comparison::MoreThan,
        StatValue::Amount(&Amount::Power(target())),
    );
    static DESTROYED: crate::Effect = destroy(permanents(STRONGER));
    static ONE: crate::Effect = destroy(target());
    static RESOLVING: [Ability; 1] = [Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&DESTROYED)];
    static CHOSEN: [Ability; 1] = [Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::permanent(STRONGER)])
        .effect(&ONE)];
    static NO_TARGET: [Ability; 1] = [Ability::spell().effect(&DESTROYED)];
    assert_eq!(checked(&RESOLVING), Ok(()));
    assert!(matches!(checked(&CHOSEN), Err(Malformed::StatValue(_))));
    assert!(checked(&NO_TARGET).is_err());
}
