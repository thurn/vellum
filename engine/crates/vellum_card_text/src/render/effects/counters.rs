//! The words of instructions about counters: "put two +1/+1 counters on target creature".

use super::super::Ctx;
use super::values;
use crate::effect::{Amount, Effect, Objects, Players};
use vellum_card::CounterEffect;

impl Ctx {
    /// The clauses of an instruction about counters.
    pub(super) fn counter_clauses(&mut self, effect: &Effect) -> Vec<String> {
        match *effect {
            Effect::Counters(CounterEffect::AddRandomMissingCounter { objects, kinds }) => {
                self.add_random_missing_counter(objects, kinds)
            }
            Effect::Counters(CounterEffect::AddCounterOfChoice { objects, kinds }) => {
                self.add_counter_of_choice(objects, kinds)
            }
            Effect::AddCounters {
                kind,
                count: Amount::Divided { spec, total },
                ..
            } => self.distribute_counters(kind, spec, total),
            // "For each opponent who can't, put two +1/+1 counters on this creature."
            Effect::AddCounters {
                objects,
                kind,
                count: Amount::Times(n, &Amount::PlayerCount(unable @ Players::Unable)),
            } => {
                let who = self.player(unable).replacen("each ", "", 1);
                let mut said = self.counters(objects, kind, Amount::Fixed(n), true);
                crate::render::clauses::prefix(&mut said, &format!("for each {who}, "));
                said
            }
            Effect::AddCounters {
                objects,
                kind,
                count,
            } => {
                let said = values::on_each_of(objects, self.counters(objects, kind, count, true));
                // "Put a +1/+1 counter on each other creature you control. They gain flying."
                if let Objects::Other(Objects::All { .. }) = objects {
                    self.plural = true;
                }
                said
            }
            Effect::Counters(CounterEffect::DistributeCounters {
                objects,
                kind,
                count,
                some,
            }) => self.distribute_among(objects, kind, Amount::Fixed(count), some),
            Effect::Counters(CounterEffect::DistributeCountersBy {
                objects,
                kind,
                count,
                some,
            }) => self.distribute_among(objects, kind, count, some),
            Effect::AddPlayerCounters {
                player,
                kind,
                count,
            } => vec![self.player_gets_counters(player, kind, count)],
            Effect::Counters(CounterEffect::RemoveAllCounters(objects)) => {
                self.remove_all_counters(objects)
            }
            Effect::Counters(CounterEffect::RemoveAllCountersFrom(from)) => {
                self.remove_all_counters_from(from)
            }
            Effect::Counters(CounterEffect::DoubleCounters { objects, kind }) => {
                self.double_counters(objects, kind)
            }
            Effect::Counters(CounterEffect::DoublePlayerCounters { player, kind }) => {
                self.double_player_counters(player, kind)
            }
            Effect::Counters(CounterEffect::MoveCounter { kind, from, to }) => {
                self.move_counter(kind, from, to)
            }
            Effect::Counters(CounterEffect::MoveOneOfEachMissingCounter { from, to }) => {
                self.move_one_of_each_missing_counter(from, to)
            }
            Effect::Counters(CounterEffect::MoveSomeCounters { from, to }) => {
                self.move_some_counters(from, to)
            }
            Effect::Counters(CounterEffect::AddCountersToBoth {
                first,
                second,
                kind,
                count,
            }) => self.counters_to_both(first, second, kind, count),
            Effect::Counters(CounterEffect::AddCounterKinds { objects, kinds }) => {
                self.counter_kinds(objects, kinds)
            }
            Effect::Counters(CounterEffect::PutCountersOf { from, to }) => {
                self.put_counters_of(from, to)
            }
            Effect::Counters(CounterEffect::PutOneOfEachTriggeredCounterKind(to)) => {
                self.put_triggered_kinds(to)
            }
            Effect::Counters(CounterEffect::PutTriggeredCounters(to)) => {
                self.put_triggered_counters(to)
            }
            Effect::Counters(CounterEffect::AddCountersBy {
                player,
                objects,
                kind,
                count,
            }) => self.counters_by(player, objects, kind, count),
            Effect::Counters(CounterEffect::AddCountersUpTo {
                objects,
                kind,
                most,
            }) => self.counters_up_to(objects, kind, most),
            Effect::Counters(CounterEffect::EntersWithAdditional {
                spells,
                kind,
                count,
            }) => self.enters_with_additional(spells, kind, count),
            Effect::Monstrosity(Amount::X)
                if (self.ability).is_some_and(|ability| ability.cost().rolls_die().is_some()) =>
            {
                vec!["monstrosity X, where X is the result".to_owned()]
            }
            Effect::Monstrosity(count @ (Amount::Fixed(_) | Amount::X)) => {
                vec![format!("monstrosity {}", self.amount(count))]
            }
            Effect::Monstrosity(count) => {
                vec![format!("monstrosity X, where X is {}", self.amount(count))]
            }
            Effect::Adapt(n) => vec![format!("adapt {n}")],
            _ => unreachable!("`effect_clauses` sends no other instruction here"),
        }
    }
}
