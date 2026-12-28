//! "Whenever one or more of your opponents are attacked" says nothing of who attacks, or of which
//! creatures or how many do ([`crate::trigger::Declared::at_your_opponents`]).

use super::{Checked, Malformed};
use crate::effect::Players;
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// Whether `trigger`, if it is about attacks on opponents, is written only as
/// [`Trigger::your_opponents_are_attacked`].
pub(super) const fn check(trigger: &Trigger) -> Checked {
    let (TriggerEvent::PlayerAttacks(declared) | TriggerEvent::AttacksWith(declared)) =
        trigger.event
    else {
        return Ok(());
    };
    if !declared.is_at_your_opponents() {
        return Ok(());
    }
    if matches!(trigger.event, TriggerEvent::PlayerAttacks(_))
        && matches!(trigger.subject, Subject::A(Filter::Any))
        && matches!(trigger.whose, Players::EachPlayer)
        && declared.number() == 1
        && !declared.is_exact()
        && !declared.is_at_you()
        && !declared.is_at_your_planeswalkers()
        && !declared.per_planeswalker()
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "\"one or more of your opponents are attacked\" with a count or kind of attacker",
        ))
    }
}
