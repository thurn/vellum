//! The template of an instruction done again and again: "repeat this process".

use crate::effect::{Amount, Condition, Effect, Objects, PaidAmount, Players, Stop};
use crate::render::Ctx;
use crate::trigger::TriggerEvent;

impl Ctx {
    /// "Exile a card, then [do something with it]. If the exiled card is a [kind] card, repeat
    /// this process." The pass exiles, the repeat does that something and goes again while the
    /// card is of that kind, and the same instruction follows for the last card.
    pub(in crate::render) fn repeat_on_exiled(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Repeat {
                body,
                stop: Stop::UnlessThen { condition, then },
                ..
            },
            ref last,
        ] = effects
        else {
            return None;
        };
        let (&Effect::Sequence(steps), &Condition::Is(Objects::Those, filter)) = (body, condition)
        else {
            return None;
        };
        if !matches!(steps.last(), Some(Effect::Exile(Objects::Those))) {
            return None;
        }
        let mut clauses = self.effect(body);
        let made = self.effect(then);
        // The instruction after the loop is the one the loop does, said once.
        if self.effect(last) != made {
            return None;
        }
        clauses.extend(made);
        let kind = crate::render::filters::Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        clauses.push(format!("if the exiled card is {card}, repeat this process"));
        Some(clauses)
    }

    /// How often a pass is made: "three times", and "that many times" of what the event
    /// carried, which is a count here and not "that amount".
    fn times_said(&mut self, times: Amount) -> String {
        if let Amount::Fixed(n) = times {
            return format!("{} times", crate::render::words::number(n));
        }
        match self.number_or_x(times) {
            said if said == "that amount" => "that many times".to_owned(),
            said => format!("{said} times"),
        }
    }

    /// "... You may repeat this process any number of times", or "... If [condition], repeat
    /// this process": the body's clauses, then the one that says when it is done again.
    pub(super) fn repeat(&mut self, player: Players, body: &Effect, stop: Stop) -> Vec<String> {
        if let Stop::Times(times) = stop
            && let Effect::ChangeRule {
                rule,
                duration: crate::Duration::EndOfTurn,
            } = body
            && matches!(rule.what, crate::Governed::ExtraLandPlays(1))
        {
            let who = self.player(rule.players);
            let count = self.amount(*times);
            return vec![format!("{who} may play {count} additional lands this turn")];
        }
        let mut clauses = self.effect(body);
        // "Repeat this process once", or "then repeat this process X more times": the passes
        // after the first, of the count of them all.
        let again = match stop {
            Stop::Times(Amount::Fixed(2)) => Some("repeat this process once".to_owned()),
            Stop::Times(Amount::Plus(1, more)) => Some(format!(
                "then repeat this process {} more times",
                self.amount(**more)
            )),
            Stop::Times(_)
            | Stop::PlayerChooses
            | Stop::Unless(_)
            | Stop::UnlessThen { .. }
            | Stop::UnlessPaid => None,
        };
        if let Some(again) = again {
            clauses.push(again);
            return clauses;
        }
        // "For each {R}{R} spent to cast it, it gets +1/+0 and gains trample": the pass is
        // said once, after what counts the passes.
        if let Stop::Times(times) = stop
            && let Some((1, group)) = super::super::words::spent_groups(*times)
        {
            let body = clauses.join(" and ");
            return vec![format!("for each {group} spent to cast it, {body}")];
        }
        // "Whenever you lose life, for each 1 life you lost, exile a permanent you control".
        if let Stop::Times(Amount::Carried) = stop
            && self.trigger.is_some_and(|trigger| {
                trigger.event == TriggerEvent::LosesLife && trigger.whose == Players::You
            })
        {
            return vec![format!(
                "for each 1 life you lost, {}",
                clauses.join(" and ")
            )];
        }
        // "For each five counters removed this way, take an extra turn after this one."
        if let Some(said) = self.repeat_per_counters(body, stop, &clauses) {
            return said;
        }
        if let Stop::Times(times) = stop {
            let times = self.times_said(*times);
            // What every pass acted on is what "those" means next.
            self.plural = true;
            if let [clause] = &mut clauses[..] {
                *clause = format!("{clause} {times}");
            } else {
                clauses.insert(0, format!("repeat the following process {times}"));
            }
            return clauses;
        }
        // "Destroy target creature you control unless you pay {3} and repeat this process."
        if let Stop::UnlessPaid = stop {
            if let Some(last) = clauses.last_mut() {
                last.push_str(" and repeat this process");
            }
            return clauses;
        }
        clauses.push(match stop {
            Stop::Times(_) | Stop::UnlessPaid => unreachable!("worded above"),
            Stop::PlayerChooses => {
                let who = self.player(player);
                format!("{who} may repeat this process any number of times")
            }
            // "Repeat this process until no one puts a card onto the battlefield": each
            // player in turn may put one, and a pass in which any did is followed by another.
            Stop::Unless(Condition::Did)
                if clauses.last().is_some_and(|said| {
                    said.starts_with("starting with you, each player may put")
                        && said.ends_with("onto the battlefield")
                }) =>
            {
                "repeat this process until no one puts a card onto the battlefield".to_owned()
            }
            Stop::Unless(condition) => {
                format!("if {}, repeat this process", self.condition(*condition))
            }
            Stop::UnlessThen { condition, then } => self.then_repeated(body, *condition, then),
        });
        clauses
    }

    /// "If [condition], [then] and repeat this process", after `body`.
    fn then_repeated(&mut self, body: &Effect, condition: Condition, then: &Effect) -> String {
        let milled_filter = match condition {
            Condition::Is(Objects::Those, filter)
            | Condition::Compare(
                Amount::Count(&Objects::Matching(&Objects::Those, filter)),
                crate::effect::Comparison::AtLeast,
                Amount::Fixed(1),
            ) => Some(filter),
            _ => None,
        };
        let condition = if let Some(filter) = milled_filter
            && matches!(
                body,
                Effect::Mill {
                    count: Amount::Fixed(1),
                    ..
                } | Effect::Sequence([
                    ..,
                    Effect::Mill {
                        count: Amount::Fixed(1),
                        ..
                    }
                ])
            ) {
            let kind = crate::render::filters::Kind::Card(None);
            let card = self.noun(filter, kind).indefinite(kind);
            format!("{card} was milled this way")
        } else {
            self.condition(condition)
        };
        let action = match (*body, *then) {
            (
                Effect::Reveal(Objects::LibraryTop {
                    players: &Players::You,
                    ..
                }),
                Effect::PutIntoGraveyard(Objects::Those),
            ) => format!("put {} into your graveyard", self.objects(Objects::Those)),
            _ => crate::render::words::list(&self.effect(then), "and"),
        };
        format!("if {condition}, {action} and repeat this process")
    }

    /// The wording of a pass made once for every few counters, removed or put.
    fn repeat_per_counters(
        &self,
        body: &Effect,
        stop: Stop,
        clauses: &[String],
    ) -> Option<Vec<String>> {
        if made_every_few(body, stop) {
            return Some(clauses.to_vec());
        }
        let Stop::Times(&Amount::DividedBy {
            of: &Amount::Paid(PaidAmount::CountersPaid),
            by,
        }) = stop
        else {
            return None;
        };
        if by == 0 || self.counters_removed().is_none() {
            return None;
        }
        let counters = if by == 1 {
            "counter".to_owned()
        } else {
            format!("{} counters", super::super::words::number(by))
        };
        Some(vec![format!(
            "for each {counters} removed this way, {}",
            clauses.join(" and ")
        )])
    }
}

/// A reflexive ability made once for every few counters put still reads "When you do" (see
/// CR 603.12a): the count is left to the rulings.
fn made_every_few(body: &Effect, stop: Stop) -> bool {
    matches!(
        (stop, body),
        (
            Stop::Times(Amount::DividedBy {
                of: Amount::ThatMany,
                ..
            }),
            Effect::Reflexive { .. }
        )
    )
}
