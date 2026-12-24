//! Which triggers at a step of each player's turn call the active player "that player".

use crate::effect::{Effect, Players};
use crate::trigger::TriggerEvent;

/// Whether an instruction of `ability`, or one in its sequence, is carried out for each player
/// in turn.
fn loops_over_players(ability: &crate::Ability) -> bool {
    let crate::Behavior::Data(effect) = ability.body() else {
        return false;
    };
    let steps = if let Effect::Sequence(steps) = effect {
        steps
    } else {
        std::slice::from_ref(effect)
    };
    steps
        .iter()
        .any(|step| matches!(step, Effect::ForEachPlayer { .. }))
}

/// Whether `ability` triggers at a step of each player's turn and its effect refers to the
/// active player as "that player".
pub(in crate::render) fn names_the_steps_player(ability: &crate::Ability) -> bool {
    let Some(trigger) = ability.trigger() else {
        return false;
    };
    if !matches!(
        trigger.event,
        TriggerEvent::Step(_) | TriggerEvent::FirstStep(_) | TriggerEvent::MainPhase
    ) || trigger.whose != Players::EachPlayer
        || trigger.delayed
        || trigger.next_turn
        || trigger.exact_turn
        // Inside a loop over players, "that player" is the one whose turn at the loop it is.
        || loops_over_players(ability)
    {
        return false;
    }
    let mut found = false;
    ability.walk(&mut |node| {
        found |= matches!(node, crate::walk::Node::Players(Players::ThatPlayer));
    });
    found
}
