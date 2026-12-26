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
