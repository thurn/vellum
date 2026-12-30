//! The checks of what an effect says of the creatures that its ability's target damages
//! ([`Filter::DEALT_DAMAGE_BY_TARGET`]).

use super::*;
use crate::effect::build::{change_rule, replace_until};
use crate::{Replacement, RuleChange};

/// Only an ability with a target can keep what it damages, as a resolving instruction.
#[test]
fn only_an_ability_with_a_target_asks_what_the_target_damages() {
    const BAN: Effect = change_rule(
        &RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE,
        Duration::EndOfTurn,
    );
    const EXILE: Effect = replace_until(&Replacement::DIES_DAMAGED_BY_TARGET, Duration::EndOfTurn);
    const AIMED: Ability = Ability::spell().targeting(&[TargetSpec::creature()]);
    const AIMED_BAN: &[Ability] = &[AIMED.effect(&BAN)];
    const AIMED_EXILE: &[Ability] = &[AIMED.effect(&EXILE)];
    const LOOSE_BAN: &[Ability] = &[Ability::spell().effect(&BAN)];
    const LOOSE_EXILE: &[Ability] = &[Ability::spell().effect(&EXILE)];
    const STANDING: &[Ability] = &[Ability::rule_change(
        &RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE,
    )];
    assert_eq!(checked(AIMED_BAN), Ok(()));
    assert_eq!(checked(AIMED_EXILE), Ok(()));
    assert!(checked(LOOSE_BAN).is_err());
    assert!(checked(LOOSE_EXILE).is_err());
    assert!(checked(STANDING).is_err());
}
