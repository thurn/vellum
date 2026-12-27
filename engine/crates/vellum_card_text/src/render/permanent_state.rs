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
