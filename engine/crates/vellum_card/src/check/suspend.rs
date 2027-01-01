//! Suspend's three abilities: the special action [`Ability::suspend`] or [`Ability::suspend_x`], then
//! [`crate::SUSPEND_UPKEEP`] and [`crate::SUSPEND_CAST`]. The renderer says all three in the
//! special action's keyword line, so a face that lists the special action lists the other two
//! right after it.

use super::{Checked, Malformed};
use crate::CounterEffect;
use crate::ability::{Ability, Behavior, Timing};
use crate::counter::CounterKind;
use crate::definition::Face;
use crate::effect::Effect;
use crate::ids::Zone;
use crate::trigger::TriggerEvent;

/// Whether each suspend special action of `face` is followed by suspend's two triggered
/// abilities ([`Malformed::Suspend`]).
pub(super) const fn face(face: &Face) -> Checked {
    let abilities = face.abilities;
    let mut i = 0;
    while i < abilities.len() {
        if is_suspend(&abilities[i])
            && !(i + 2 < abilities.len()
                && is_upkeep(&abilities[i + 1])
                && is_last_counter(&abilities[i + 2]))
        {
            return Err(Malformed::Suspend);
        }
        i += 1;
    }
    Ok(())
}

/// Suspend's special action: the only special action that may be taken when its card could be
/// cast.
const fn is_suspend(ability: &Ability) -> bool {
    ability.is_special_action() && matches!(ability.timing(), Timing::AsCastable)
}

/// A triggered ability that works in exile and removes a time counter from its card.
const fn is_upkeep(ability: &Ability) -> bool {
    ability.trigger().is_some()
        && ability.zones().contains(Zone::Exile)
        && matches!(
            ability.body(),
            Behavior::Data(Effect::Counters(CounterEffect::RemoveCounters {
                kind: Some(CounterKind::Time),
                up_to: false,
                ..
            }))
        )
}

/// A triggered ability that works in exile and triggers as the last time counter is removed.
const fn is_last_counter(ability: &Ability) -> bool {
    ability.zones().contains(Zone::Exile)
        && matches!(
            ability.trigger(),
            Some(trigger) if matches!(trigger.event, TriggerEvent::LastCounterRemoved(CounterKind::Time))
        )
}

#[cfg(test)]
mod tests {
    use super::{Malformed, face};
    use crate::mana::mana;
    use crate::{Ability, Face, SUSPEND_CAST, SUSPEND_UPKEEP};

    /// A face that suspends for X says both triggered abilities in the same line, so it lists them
    /// right after the special action, as one with a fixed number does.
    #[test]
    fn suspend_x_needs_its_two_triggered_abilities() {
        const SUSPEND: Ability = Ability::suspend_x(mana("{X}{3}{U}"));
        let checked = |abilities| face(&Face::EMPTY.abilities(abilities));
        assert_eq!(checked(&[SUSPEND, SUSPEND_UPKEEP, SUSPEND_CAST]), Ok(()));
        assert_eq!(checked(&[SUSPEND]), Err(Malformed::Suspend));
        assert_eq!(checked(&[SUSPEND, SUSPEND_UPKEEP]), Err(Malformed::Suspend));
        assert_eq!(
            checked(&[SUSPEND, SUSPEND_CAST, SUSPEND_UPKEEP]),
            Err(Malformed::Suspend)
        );
    }

    #[test]
    fn suspend_x_refuses_zero_and_has_no_fixed_number() {
        const SUSPEND: Ability = Ability::suspend_x(mana("{X}{W}{W}"));
        assert!(SUSPEND.is_suspend_x());
        assert_eq!(SUSPEND.suspend_time(), None);
        assert_eq!(SUSPEND.least_x(), 1);
        assert!(!Ability::suspend(2, mana("{W}")).is_suspend_x());
    }
}
