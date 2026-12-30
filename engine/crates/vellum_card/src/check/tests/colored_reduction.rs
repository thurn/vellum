//! Changes of colored mana alone ([`SpellCost::LessColoredMana`] and
//! [`SpellCost::MoreColoredMana`]).

use super::checked;
use crate::check::Malformed;
use crate::continuous::{RuleChange, SpellCost};
use crate::effect::{Objects, Recipients};
use crate::filter::Filter;
use crate::mana::{ManaCost, mana};
use crate::{Ability, Players};

/// Its symbols are colored, and it is not read from what a spell targets, whose price is found
/// before the spell's own symbols are.
#[test]
fn a_change_of_colored_mana_alone_has_colored_symbols_and_reads_no_target() {
    static RED_GREEN: ManaCost = mana("{R}{G}");
    static GENERIC: ManaCost = mana("{1}{R}");
    static COLORLESS: ManaCost = mana("{C}");
    let checked_rule = |spells, change| {
        let rule = RuleChange::spell_costs(Players::You, spells, change);
        checked(Box::leak(Box::new([Ability::rule_change(Box::leak(
            Box::new(rule),
        ))])))
    };
    let refused = Err(Malformed::ReductionSymbols);
    let targeting_this = Filter::Targets {
        what: &Recipients::Permanents(Objects::This),
        only: false,
    };
    for change in [SpellCost::LessColoredMana, SpellCost::MoreColoredMana] {
        assert_eq!(checked_rule(Filter::Any, change(&RED_GREEN)), Ok(()));
        assert_eq!(checked_rule(Filter::Any, change(&GENERIC)), refused);
        assert_eq!(checked_rule(Filter::Any, change(&COLORLESS)), refused);
        assert_eq!(checked_rule(targeting_this, change(&RED_GREEN)), refused);
    }
}
