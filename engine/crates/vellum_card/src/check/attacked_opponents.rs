//! "Whenever one or more of your opponents are attacked", "whenever enchanted player is attacked" and
//! "when you attack enchanted opponent ... or when they attack you" say nothing of which creatures
//! attack or how many do ([`crate::trigger::Declared::at_your_opponents`],
//! [`crate::trigger::Declared::at_enchanted_player`],
//! [`crate::trigger::Declared::between_you_and_enchanted`]). "Whenever you attack enchanted player" is
//! the second with you as the one who attacks.

use super::{Checked, Malformed};
use crate::effect::Players;
use crate::filter::Filter;
use crate::trigger::{Declared, Subject, Trigger, TriggerEvent};

/// "Whenever one or more Devils you control attack one or more players" is written only as
/// [`Trigger::attack_players`]: whom it records takes the place of how many attack.
const fn at_players(trigger: &Trigger, declared: Declared) -> Checked {
    if matches!(trigger.event, TriggerEvent::PlayerAttacks(_))
        && matches!(trigger.subject, Subject::A(_))
        && matches!(trigger.whose, Players::You)
        && declared.is_only_at_players()
        && !trigger.delayed
        && trigger.alternative.is_none()
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "\"attack one or more players\" with a count of attackers, or of another player's",
        ))
    }
}

/// Whether `trigger`, if it is about attacks on opponents, on enchanted player, or between you and
/// them, is written only as [`Trigger::your_opponents_are_attacked`],
/// [`Trigger::enchanted_player_is_attacked`], which may also be "whenever you attack enchanted
/// player", or [`Trigger::you_and_enchanted_attack`].
pub(super) const fn check(trigger: &Trigger) -> Checked {
    let (TriggerEvent::PlayerAttacks(declared) | TriggerEvent::AttacksWith(declared)) =
        trigger.event
    else {
        return Ok(());
    };
    if declared.is_at_players() {
        return at_players(trigger, declared);
    }
    if !declared.is_at_your_opponents()
        && !declared.is_at_enchanted_player()
        && !declared.is_between_you_and_enchanted()
    {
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
        && !(declared.is_between_you_and_enchanted()
            && (declared.is_at_your_opponents() || declared.per_player()))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "\"one or more of your opponents are attacked\", \"enchanted player is attacked\" or \"you attack enchanted opponent\" with a count or kind of attacker",
        ))
    }
}
