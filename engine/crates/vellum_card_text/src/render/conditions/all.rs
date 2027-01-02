//! "You control a Forest and a Plains": several conditions that must all hold, said as one.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::list;
use super::controls;
use super::turns::first_of_turn;
use crate::effect::{Condition, Objects, Players};
use crate::ids::Zone;

impl Ctx {
    pub(super) fn all_conditions(&mut self, conditions: &[Condition]) -> String {
        if let Some(clause) = self.lives_within(conditions) {
            return clause;
        }
        if let Some(clause) = self.same_graveyard(conditions) {
            return clause;
        }
        if let Some(clause) = self.both_cast(conditions) {
            return clause;
        }
        // "If this spell was cast from anywhere other than your hand" or "if you cast it from
        // anywhere other than your hand": it was cast, so a copy or an uncast permanent is left
        // out, and the zone it was cast from was not your hand.
        if let &[
            Condition::Cast(objects),
            Condition::Not(&Condition::CastFrom(other, Zone::Hand)),
        ] = conditions
            && objects == other
        {
            if objects == Objects::This && self.is_a_spell() {
                return "this spell was cast from anywhere other than your hand".to_owned();
            }
            let what = self.condition_subject(objects);
            return format!("you cast {what} from anywhere other than your hand");
        }
        // "If a nonland permanent is sacrificed this way": something was, and it was one.
        if let &[Condition::Did, Condition::Is(Objects::Sacrificed, filter)] = conditions {
            let kind = Kind::Permanent;
            let noun = self.noun(filter, kind).indefinite(kind);
            return format!("{noun} is sacrificed this way");
        }
        // "If an opponent created a token this way": the target player made the copy, and is one.
        if let &[
            Condition::Did,
            Condition::IsPlayer(Players::Target(_), Players::EachOpponent),
        ] = conditions
            && (self.ability).is_some_and(|ability| ability.copies_triggered_on())
        {
            return "an opponent created a token this way".to_owned();
        }
        // "If it's the first combat phase of your turn."
        if let &[Condition::TurnOf(players), Condition::FirstOfTurn(step)] = conditions {
            let whose = format!("{} turn", self.possessive(players));
            return format!(
                "it's {}",
                first_of_turn(step).replacen("the turn", &whose, 1)
            );
        }
        if let Some(clause) = self.attached_undamaging(conditions) {
            return clause;
        }
        if let Some(clause) = self.owns_in_each_zone(conditions) {
            return clause;
        }
        let each: Vec<String> = conditions.iter().map(|&c| self.condition(c)).collect();
        if let Some(rest) = each
            .iter()
            .map(|s| s.strip_prefix("you control "))
            .collect::<Option<Vec<_>>>()
            && rest.len() >= 2
        {
            if let Some(clause) = controls::named_together(&rest) {
                return clause;
            }
            let owned: Vec<String> = rest.into_iter().map(str::to_owned).collect();
            format!("you control {}", list(&owned, "and"))
        } else {
            list(&each, "and")
        }
    }
}
