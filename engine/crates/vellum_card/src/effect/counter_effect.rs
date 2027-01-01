//! [`CounterEffect`]: instructions that put, move, remove or double counters (CR 122), reached through
//! [`crate::Effect::Counters`]. [`crate::Effect::AddCounters`], the plain "put counters", stays on
//! [`crate::Effect`].

use crate::{Amount, CounterKind, Objects, Players, Recipients};

/// An instruction about counters.
#[derive(Clone, Copy, Debug)]
pub enum CounterEffect {
    /// "Put a [kind] or [kind] counter on [objects]", chosen as it resolves (CR 608.2d).
    AddCounterOfChoice {
        objects: Objects,
        kinds: &'static [CounterKind],
    },
    /// Puts one uniformly random counter from the listed kinds each permanent lacks, if any.
    AddRandomMissingCounter {
        objects: Objects,
        kinds: &'static [CounterKind],
    },
    /// Put `count` counters of `kind` on both permanents at once ([`super::build::add_counters_to_both`]).
    AddCountersToBoth {
        first: Objects,
        second: Objects,
        kind: CounterKind,
        count: u8,
    },
    /// "[Player] puts [count] [kind] counters on [objects]"
    /// ([`super::build::player_adds_counters`]): the named player puts them (CR 122.6).
    AddCountersBy {
        player: Players,
        objects: Objects,
        kind: CounterKind,
        count: u8,
    },
    /// Put several kinds of counters at once, each with its own count ([`super::build::add_counter_kinds`]).
    AddCounterKinds {
        objects: Objects,
        kinds: &'static [(CounterKind, u8)],
    },
    /// "Put up to [most] [kind] counters on [objects]" ([`super::build::add_counters_up_to`]).
    AddCountersUpTo {
        objects: Objects,
        kind: CounterKind,
        most: u8,
    },
    /// "[Spells] enter with [count] additional [kind] counters" ([`super::build::enters_with_additional`]).
    EntersWithAdditional {
        spells: Objects,
        kind: CounterKind,
        count: Amount,
    },
    /// "Distribute [count] [kind] counters among any number of [objects]", which are no targets.
    DistributeCounters {
        objects: Objects,
        kind: CounterKind,
        count: u8,
        some: bool,
    },
    DistributeCountersBy {
        objects: Objects,
        kind: CounterKind,
        count: Amount,
        some: bool,
    },
    /// "Remove [count or all] [kind, or any] counters from [objects]", `up_to` that many (CR 122.1).
    RemoveCounters {
        objects: Objects,
        kind: Option<CounterKind>,
        count: Amount,
        up_to: bool,
    },
    /// "Remove [count] [kind] counters from [player]" ([`super::build::remove_a_player_counter`]).
    RemovePlayerCounters {
        player: Players,
        kind: Option<CounterKind>,
        count: Amount,
        up_to: bool,
    },
    /// "Remove all counters from [objects]": every counter of every kind (CR 122.1).
    RemoveAllCounters(Objects),
    /// Remove every kind of counter from the selected objects or players (CR 122.1).
    RemoveAllCountersFrom(Recipients),
    /// "Double the number of [kind] counters on [objects]" (see CR 701.10e): give each as many as it
    /// has. With no kind, "double the number of each kind of counter on [objects]", each on its own.
    DoubleCounters {
        objects: Objects,
        kind: Option<CounterKind>,
    },
    /// "Double the number of [kind] counters [player] has" (see CR 701.10e). With no kind, "double
    /// the number of each kind of counter [player] has", counting each kind before adding.
    DoublePlayerCounters {
        player: Players,
        kind: Option<CounterKind>,
    },
    /// [`super::build::move_counter`], or with no kind [`super::build::move_any_counter`].
    MoveCounter {
        kind: Option<CounterKind>,
        from: Objects,
        to: Objects,
    },
    /// "Put [from]'s counters on [to]" ([`super::build::put_counters_of`]).
    PutCountersOf { from: Objects, to: Objects },
    /// [`super::build::move_one_of_each_missing_counter`].
    MoveOneOfEachMissingCounter { from: Objects, to: Objects },
    /// "Move one or more counters from [from] onto [to]" ([`super::build::move_some_counters`]).
    MoveSomeCounters { from: Objects, to: Objects },
    /// Put one counter of each kind the event put ([`super::build::put_one_of_each_triggered_kind`]).
    PutOneOfEachTriggeredCounterKind(Objects),
    /// Put the same number and kind of counters the event put ([`super::build::put_triggered_counters`]).
    PutTriggeredCounters(Objects),
}
