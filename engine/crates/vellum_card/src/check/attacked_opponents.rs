//! "Whenever one or more of your opponents are attacked" and "whenever enchanted player is
//! attacked" say nothing of who attacks, or of which creatures or how many do
//! ([`crate::trigger::Declared::at_your_opponents`],
//! [`crate::trigger::Declared::at_enchanted_player`]). "Whenever you attack enchanted player" is
//! the latter with you as the one who attacks.

use super::{Checked, Malformed};
use crate::effect::Players;
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// Whether `trigger`, if it is about attacks on opponents or on enchanted player, is written only as
/// [`Trigger::your_opponents_are_attacked`] or [`Trigger::enchanted_player_is_attacked`], the
/// second also as "whenever you attack enchanted player".
pub(super) const fn check(trigger: &Trigger) -> Checked {
    let (TriggerEvent::PlayerAttacks(declared) | TriggerEvent::AttacksWith(declared)) =
        trigger.event
    else {
        return Ok(());
    };
    if !declared.is_at_your_opponents() && !declared.is_at_enchanted_player() {
        return Ok(());
    }
    if matches!(trigger.event, TriggerEvent::PlayerAttacks(_))
        && matches!(trigger.subject, Subject::A(Filter::Any))
        && (matches!(trigger.whose, Players::EachPlayer)
            || declared.is_at_enchanted_player() && matches!(trigger.whose, Players::You))
        && declared.number() == 1
        && !declared.is_exact()
        && !declared.is_at_you()
        && !declared.is_at_your_planeswalkers()
        && !declared.per_planeswalker()
        && !(declared.is_at_enchanted_player() && (declared.is_at_an_opponent() || trigger.delayed))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "\"one or more of your opponents are attacked\" or \"enchanted player is attacked\" with a count or kind of attacker",
        ))
    }
}
