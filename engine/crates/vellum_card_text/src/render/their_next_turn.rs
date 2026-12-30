//! A delayed triggered ability about a player that lasts until the end of that player's next turn.

use super::Ctx;
use super::words::step_name;
use crate::ability::Behavior;
use crate::characteristics::Types;
use crate::continuous::{Duration, Governed, RuleChange, When};
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::index::AbilityIx;
use crate::trigger::TriggerEvent;

impl Ctx {
    /// "Until the end of defending player's next turn, that player gets two rad counters whenever
    /// they cast a spell": the duration names the player, and the event comes last. Nothing of an
    /// ability with another duration, or of one without an event to word last.
    pub(super) fn grant_until_their_next_turn(
        &mut self,
        ability: AbilityIx,
        player: Players,
    ) -> Option<Vec<String>> {
        let granted = self.face?.abilities.get(ability.index())?;
        if granted.trigger()?.until != Some(Duration::EndOfTheirNextTurn) {
            return None;
        }
        let whose = self.possessive(player);
        let mut clauses = self.delayed(granted);
        let first = clauses.first_mut()?;
        let (event, effect) = first.split_once(", ")?;
        let event = event.replacen("whenever that player casts ", "whenever they cast ", 1);
        *first = format!("until the end of {whose} next turn, {effect} {event}");
        Some(clauses)
    }

    /// "Target opponent chooses any number of creatures they control. During that player's next
    /// turn, the chosen creatures attack if able, and other creatures can't attack. At the beginning
    /// of that turn's end step, destroy each of the chosen creatures that didn't attack this turn."
    pub(super) fn chosen_attack_next_turn(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            choose @ Effect::ChooseCards {
                player: Players::Target(_),
                ..
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        players: Players::Target(_),
                        what: Governed::MustAttack(Objects::Those),
                        when: When::AsUsual,
                    },
                duration: Duration::DuringTheirNextTurn,
            },
            Effect::ChangeRule {
                rule: ban,
                duration: Duration::DuringTheirNextTurn,
            },
            Effect::Delay {
                ability,
                carrying: None,
                object: Some(Objects::Those),
                player: Some(Players::Target(_)),
            },
        ] = effects
        else {
            return None;
        };
        let (true, When::Never, Players::Target(_)) =
            (ban.what.spares_those(), ban.when, ban.players)
        else {
            return None;
        };
        let Filter::All([Filter::Types(Types::CREATURE), _]) = ban.what.started_group()? else {
            return None;
        };
        let ability = self.face?.abilities.get(ability.index())?;
        let trigger = ability.trigger().filter(|t| t.waits_for_their_turn())?;
        let TriggerEvent::Step(step) = trigger.event else {
            return None;
        };
        let Behavior::Data(Effect::Destroy {
            objects: Objects::Matching(Objects::Carried, Filter::Not(Filter::AttackedThisTurn)),
            ..
        }) = ability.body()
        else {
            return None;
        };
        let choose = self.effect(choose).join(" ");
        let step = self.whose_step(trigger, step_name(step));
        Some(format!(
            "{choose}. during that player's next turn, the chosen creatures attack if able, and \
             other creatures can't attack. at the beginning of {step}, destroy each of the chosen \
             creatures that didn't attack this turn"
        ))
    }
}
