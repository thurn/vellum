//! Which triggers at a step of each player's turn call the active player "that player", and the
//! words of a trigger on a main phase or on a sacrifice made while casting.

use super::super::Ctx;
use crate::ReducingKeyword;
use crate::effect::{Effect, Players};
use crate::trigger::{Trigger, TriggerEvent};

impl Ctx {
    /// "At the beginning of your next main phase", and of one that waits only until the turn ends
    /// ([`Trigger::next_this_turn`]), "this turn" after it.
    pub(super) fn main_phase_text(&mut self, trigger: &Trigger) -> String {
        let phase = self.whose_step(trigger, "main phase");
        let this_turn = if trigger.this_turn { " this turn" } else { "" };
        format!("at the beginning of {phase}{this_turn}")
    }

    /// "When you sacrifice this creature while casting a spell with emerge"
    /// ([`TriggerEvent::SacrificedWhileCasting`]).
    pub(super) fn sacrificed_while_casting(
        &mut self,
        trigger: &Trigger,
        with: ReducingKeyword,
    ) -> String {
        let (who, third) = self.trigger_player(trigger.whose);
        let sacrifice = if third { "sacrifices" } else { "sacrifice" };
        let keyword = with.words().0.to_lowercase();
        let this = &self.this;
        format!("when {who} {sacrifice} {this} while casting a spell with {keyword}")
    }
}

/// Whether an instruction of `ability`, or one in its sequence, is carried out for each player
/// in turn, or offered to each until one accepts.
fn loops_over_players(ability: &crate::Ability) -> bool {
    let crate::Behavior::Data(effect) = ability.body() else {
        return false;
    };
    let steps = if let Effect::Sequence(steps) = effect {
        steps
    } else {
        std::slice::from_ref(effect)
    };
    steps.iter().any(|step| {
        matches!(
            step,
            Effect::ForEachPlayer { .. } | Effect::FirstWilling(..)
        )
    })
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
    // A target that player controls refers to them too: "destroy target creature that player
    // controls".
    let mut found = ability.targets().iter().any(|spec| spec.whose_carried);
    ability.walk(&mut |node| {
        found |= matches!(node, crate::Node::Players(Players::ThatPlayer));
    });
    found
}
