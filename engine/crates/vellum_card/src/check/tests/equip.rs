//! The rule changes about equip abilities ([`Governed::Equip`]).

use super::checked;
use crate::check::Malformed;
use crate::continuous::{EquipRule, Governed, RuleChange, When};
use crate::{Ability, Players};

/// Equip's timing is changed to that of an instant, and its cost is changed at no particular time.
#[test]
fn a_rule_about_equip_abilities_is_said_with_its_own_time() {
    let checked_rule = |equip, when| {
        let rule = RuleChange {
            players: Players::You,
            what: Governed::Equip(equip),
            when,
        };
        checked(Box::leak(Box::new([Ability::rule_change(Box::leak(
            Box::new(rule),
        ))])))
    };
    assert_eq!(checked_rule(EquipRule::Timing, When::AsInstant), Ok(()));
    assert_eq!(checked_rule(EquipRule::FirstIsFree, When::AsUsual), Ok(()));
    assert_eq!(
        checked_rule(EquipRule::FirstEachTurnIsFree, When::AsUsual),
        Ok(())
    );
    let refused = Err(Malformed::Rules);
    assert_eq!(checked_rule(EquipRule::Timing, When::AsUsual), refused);
    assert_eq!(
        checked_rule(EquipRule::FirstIsFree, When::AsInstant),
        refused
    );
}

/// A reduction by a number of the target says what is targeted, and one that says what is targeted
/// is by a number of it.
#[test]
fn a_reduction_by_an_amount_reads_the_target_only_where_it_says_one() {
    use crate::{AbilityCost, AbilitySources, CostedAbilities, Filter, RuleChange, Types};
    const fn less(targeting: Option<&'static Filter>, by: &'static crate::Amount) -> RuleChange {
        RuleChange::ability_costs_less_by(
            crate::Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting,
            },
            by,
        )
    }
    const CREATURE: Option<&Filter> = Some(&Filter::Types(Types::CREATURE));
    const ITS_POWER: &crate::Amount =
        &crate::Amount::Power(crate::Objects::Target(crate::SpecIx::new(0)));
    const OWN_POWER: &crate::Amount = &crate::Amount::Power(crate::Objects::This);
    const AIMED: &[Ability] = &[Ability::rule_change(&less(CREATURE, ITS_POWER))];
    const NO_TARGET: &[Ability] = &[Ability::rule_change(&less(None, ITS_POWER))];
    const NOT_ITS: &[Ability] = &[Ability::rule_change(&less(CREATURE, OWN_POWER))];
    assert_eq!(checked(AIMED), Ok(()));
    assert_eq!(checked(NO_TARGET), Err(Malformed::Rules));
    assert_eq!(checked(NOT_ITS), Err(Malformed::Rules));
}
