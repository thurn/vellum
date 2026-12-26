//! Reductions for who controls a target ([`SpellCost::LessIfTargetController`]).

use super::checked;
use crate::check::Malformed;
use crate::continuous::{RuleChange, SpellCost};
use crate::effect::{Condition, Objects, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{Ability, Players};

/// It takes some mana off, says what is targeted, and is the spell's own.
#[test]
fn a_reduction_for_a_targets_controller_is_a_spells_own() {
    const TARGETS: Filter = Filter::Targets {
        what: &Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Any,
        }),
        only: false,
    };
    let checked_rule = |spells, amount, on_the_stack| {
        let less = SpellCost::LessIfTargetController {
            amount,
            condition: &Condition::TurnOf(Players::You),
        };
        let rule = RuleChange::spell_costs(Players::You, spells, less);
        let mut ability = Ability::rule_change(Box::leak(Box::new(rule)));
        if on_the_stack {
            ability = ability.on_the_stack();
        }
        checked(Box::leak(Box::new([ability])))
    };
    assert_eq!(checked_rule(TARGETS, 3, true), Ok(()));
    let refused = Err(Malformed::Rules);
    assert_eq!(checked_rule(TARGETS, 0, true), refused);
    assert_eq!(checked_rule(Filter::Any, 3, true), refused);
    assert_eq!(checked_rule(TARGETS, 3, false), refused);
}
