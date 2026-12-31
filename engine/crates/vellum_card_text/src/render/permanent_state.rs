//! Rendering for opponent-destruction, per-object state triggers, and control-turn conditions.

use super::Ctx;
use super::filters::Kind;
use crate::{Condition, Filter, Subject, Trigger};

impl Ctx {
    pub(super) fn destroyed_by_opponent(&mut self, trigger: &Trigger) -> String {
        let what = match trigger.subject {
            Subject::A(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            Subject::Another(filter) => format!(
                "another {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::This => self.this.clone(),
            _ => "a permanent".to_owned(),
        };
        format!("whenever a spell or ability an opponent controls destroys {what}")
    }

    /// "Whenever a spell or ability an opponent controls causes a land to be put into your graveyard
    /// from the battlefield" ([`crate::TriggerEvent::PutIntoGraveyardByOpponent`]).
    pub(super) fn graveyard_by_opponent(&mut self, trigger: &Trigger) -> String {
        let what = if let Subject::A(filter) = trigger.subject {
            (self.noun(filter, Kind::Permanent)).indefinite(Kind::Permanent)
        } else {
            self.this.clone()
        };
        let whose = self.zone_owner(trigger.whose);
        format!(
            "whenever a spell or ability an opponent controls causes {what} to be put into {whose} \
             graveyard from the battlefield"
        )
    }

    /// Whether the ability waits for an opponent to put a permanent into your graveyard, so that
    /// "that card" is a card you own.
    pub(super) fn put_into_your_graveyard_by_opponent(&self) -> bool {
        (self.ability.and_then(|ability| ability.trigger())).is_some_and(|trigger| {
            trigger.event == crate::TriggerEvent::PutIntoGraveyardByOpponent
                && trigger.whose == crate::Players::You
        })
    }

    pub(super) fn permanent_state(&mut self, filter: Filter, condition: Condition) -> String {
        let what = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let state = self.condition(condition);
        format!("whenever {what} {state}")
    }

    pub(super) fn attacking_causes_trigger(&mut self, trigger: &Trigger) -> String {
        let Subject::A(filter) = trigger.subject else {
            return String::new();
        };
        let noun = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("whenever {noun} attacking causes a triggered ability of that creature to trigger")
    }

    /// "Whenever a creature entering under an opponent's control causes a triggered ability of that
    /// creature to trigger".
    pub(super) fn own_entry_causes_trigger(&mut self, trigger: &Trigger) -> String {
        let Subject::A(filter) = trigger.subject else {
            return String::new();
        };
        let noun = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let entering = match noun.strip_suffix(" an opponent controls") {
            Some(kind) => format!("{kind} entering under an opponent's control"),
            None => format!("{noun} entering"),
        };
        let kind = if noun.contains("creature") {
            "creature"
        } else {
            "permanent"
        };
        format!("whenever {entering} causes a triggered ability of that {kind} to trigger")
    }

    pub(super) fn controlled_since_turn_began(&self, positive: bool) -> String {
        let you = if positive { "you've" } else { "you haven't" };
        format!(
            "{you} controlled {} continuously since the beginning of your most recent turn",
            self.this
        )
    }

    pub(super) fn came_under_control(&self, positive: bool) -> String {
        if positive {
            format!("{} came under your control this turn", self.this)
        } else {
            format!("{} didn't come under your control this turn", self.this)
        }
    }

    pub(super) fn negated_any(&mut self, condition: Condition, items: &[Condition]) -> String {
        if let [
            Condition::Is(objects, Filter::AttackedThisTurn),
            Condition::CameUnderControlThisTurn,
        ] = *items
        {
            return format!(
                "{} didn't attack or come under your control this turn",
                self.objects(objects)
            );
        }
        format!("it's not true that {}", self.condition(condition))
    }

    pub(super) fn negated_chosen_name(&self) -> String {
        format!(
            "no card with the chosen name was {} this way",
            self.done_this_way.unwrap_or_default()
        )
    }
}
