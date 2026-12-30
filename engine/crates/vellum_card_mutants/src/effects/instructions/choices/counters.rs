//! Neighbours of the choices about counters ([`CounterChoice`]).

use vellum_card::{Amount, ChoiceEffect, CounterChoice, Effect, Filter};

use super::super::super::super::operands::{chooser, objects};
use super::super::super::super::targets::{Scope, filters_matching};
use super::super::super::accepted;
use super::Kind;

/// Neighbours of the instruction that makes `choice`.
#[allow(clippy::too_many_lines, reason = "one arm per choice")]
pub(super) fn neighbours(choice: CounterChoice, add: &mut impl FnMut(Kind, String, Effect)) {
    match choice {
        // The kinds of counters among other permanents.
        CounterChoice::PutEachKindAmong { among, onto } => {
            for (name, among) in objects(among) {
                let changed = counters(CounterChoice::PutEachKindAmong { among, onto });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        CounterChoice::MoveChosenCounters { from, to, one } => {
            let changed = counters(CounterChoice::MoveChosenCounters {
                from,
                to,
                one: !one,
            });
            if accepted(changed) {
                add(Kind::SearchFilter, "one or any number".to_owned(), changed);
            }
            for (name, from) in objects(from) {
                let changed = counters(CounterChoice::MoveChosenCounters { from, to, one });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        CounterChoice::SpreadChosenKind {
            from,
            to,
            absent_only,
        } => {
            for (name, from) in objects(from) {
                let changed = counters(CounterChoice::SpreadChosenKind {
                    from,
                    to,
                    absent_only,
                });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            for (name, to) in objects(to) {
                let changed = counters(CounterChoice::SpreadChosenKind {
                    from,
                    to,
                    absent_only,
                });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        CounterChoice::SubstituteEachKind {
            among,
            onto,
            instead,
        } => {
            for (name, among) in objects(among) {
                let changed = counters(CounterChoice::SubstituteEachKind {
                    among,
                    onto,
                    instead,
                });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        CounterChoice::AddCountersOfChoice {
            objects: on,
            options,
        } => {
            for (name, on) in objects(on) {
                let changed = counters(CounterChoice::AddCountersOfChoice {
                    objects: on,
                    options,
                });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            if let Some(&(kind, count)) = options.first() {
                let first = Effect::AddCounters {
                    objects: on,
                    kind,
                    count: vellum_card::Amount::Fixed(count),
                };
                if accepted(first) {
                    add(
                        Kind::PlacedCounter,
                        "only the first option".to_owned(),
                        first,
                    );
                }
            }
        }
        // The kinds are read from one permanent, so only its choice can differ.
        CounterChoice::AdjustEachCounterKind { on } => {
            for (name, on) in objects(on) {
                let changed = counters(CounterChoice::AdjustEachCounterKind { on });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        CounterChoice::PutUpTo {
            objects: on,
            kind,
            most,
        } => {
            for (name, on) in objects(on) {
                let changed = counters(CounterChoice::PutUpTo {
                    objects: on,
                    kind,
                    most,
                });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        CounterChoice::RepeatPlacedCounters(on) => {
            for (name, on) in objects(on) {
                let changed = counters(CounterChoice::RepeatPlacedCounters(on));
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        CounterChoice::AddEachCounterKind { to } => {
            if let vellum_card::Recipients::Permanents(on) = to {
                for (name, on) in objects(on) {
                    let changed = counters(CounterChoice::AddEachCounterKind {
                        to: vellum_card::Recipients::Permanents(on),
                    });
                    if accepted(changed) {
                        add(Kind::EffectObjects, name, changed);
                    }
                }
            }
        }
        CounterChoice::MoveAnyNumber { from, to, kind } => {
            for (name, from) in objects(from) {
                let changed = counters(CounterChoice::MoveAnyNumber { from, to, kind });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
            for (name, to) in objects(to) {
                let changed = counters(CounterChoice::MoveAnyNumber { from, to, kind });
                if accepted(changed) {
                    add(Kind::EffectObjects, name, changed);
                }
            }
        }
        // Each half of the choice made without asking.
        CounterChoice::PutOrRemoveCounter { on, kind } => {
            let count = Amount::Fixed(1);
            let put = Effect::AddCounters {
                objects: on,
                kind,
                count,
            };
            let remove = Effect::RemoveCounters {
                objects: on,
                kind: Some(kind),
                count,
                up_to: false,
            };
            for (name, half) in [("put only", put), ("removed only", remove)] {
                if accepted(half) {
                    add(Kind::SearchFilter, name.to_owned(), half);
                }
            }
        }
        // By other players, and among other permanents.
        CounterChoice::PutCounterSacrificeRest {
            players,
            among,
            kind,
        } => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::Counters(
                    CounterChoice::PutCounterSacrificeRest {
                        players,
                        among,
                        kind,
                    },
                ))
            };
            for (name, players) in chooser(players) {
                add(Kind::EffectPlayers, name, build(players, among));
            }
            let valid = |filter: Filter| accepted(build(players, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(players, changed));
            }
        }
        // A removal of other counters is another card.
        CounterChoice::RemoveAnyCountersAmong { .. }
        | CounterChoice::RemoveUpToAmong { .. }
        | CounterChoice::RemoveAnyKindsAmong { .. }
        | CounterChoice::MoveCountersAmong { .. }
        | CounterChoice::DistributeMovedCounters { .. }
        | CounterChoice::DuplicateCounterKind { .. }
        | CounterChoice::AddOrRemoveCounterKind { .. }
        | CounterChoice::PutChosenCounterKind { .. }
        | CounterChoice::TimeTravel(_) => {}
    }
}

/// The instruction that makes this choice about counters.
fn counters(choice: CounterChoice) -> Effect {
    Effect::Choice(ChoiceEffect::Counters(choice))
}
