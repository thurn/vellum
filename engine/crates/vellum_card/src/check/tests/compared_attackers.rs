//! Which "creatures ... can't attack" of a permanent may compare a stat with an amount.

use super::*;
use crate::effect::build::{hand_of, permanents};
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
