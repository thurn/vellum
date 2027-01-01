//! The choices about counters that an effect asks for as its instruction is reached.

use super::{Amount, Objects, Players, Recipients};
use crate::counter::CounterKind;
use crate::filter::Filter;

/// A choice about counters: which kinds to put, remove or move, how many, and on which permanents
/// or players ([`ChoiceEffect::Counters`](super::ChoiceEffect::Counters)).
#[derive(Clone, Copy, Debug)]
pub enum CounterChoice {
    /// "Put a lore counter on [permanent] or remove one from it": the ability's controller
    /// chooses as the instruction is reached ([CR 608.2d]), for the one permanent `on` names.
    /// The removal is offered only if it has a counter of `kind`, and with one option nothing
    /// is asked. The text has no "choose one", so the ability is not modal ([CR 700.2]).
    /// Sigurd, Jarl of Ravensthorpe.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
    PutOrRemoveCounter { on: Objects, kind: CounterKind },
    /// "For each kind of counter on [permanent], put another counter of that kind on it or
    /// remove one from it": [`CounterChoice::PutOrRemoveCounter`]'s choice once for each kind
    /// the one permanent `on` names has as this applies, each chosen apart ([CR 608.2d],
    /// [CR 122.1]). Dramatist's Puppet.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    AdjustEachCounterKind { on: Objects },
    /// "For each kind of counter among [permanents], put a counter of that kind on either of
    /// [permanents]" ([`super::build::put_each_kind_among`]).
    PutEachKindAmong { among: Objects, onto: Objects },
    /// "Put your choice of [a kind counter or two kind counters] on [objects]"
    /// ([`super::build::add_counters_of_choice`]): the controller chooses one of `options` as the
    /// instruction resolves ([CR 608.2d]), and puts that many counters of that kind on `objects`.
    /// No one is asked where `objects` names nothing ([CR 609.3]). Each option has a positive
    /// count and a distinct counter kind.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
    AddCountersOfChoice {
        objects: Objects,
        options: &'static [(CounterKind, u8)],
    },
    /// "You may remove any number of [kind] counters from among [permanents]": the ability's
    /// controller picks a permanent to take one counter from, again and again, until they are
    /// done ([CR 608.2d]). The outcome is the counters removed, so a
    /// [`super::Condition::Did`] after it reads "if you do" and "that many" counts them.
    /// Galloping Lizrog.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    RemoveAnyCountersAmong { among: Objects, kind: CounterKind },
    /// Stop after at most max removals and report the actual total.
    RemoveUpToAmong {
        among: Objects,
        kind: CounterKind,
        max: u8,
    },
    /// Choose any number across all kinds on these objects and report the number removed.
    RemoveAnyKindsAmong { among: Objects },
    /// "[You] may move any number of [kind] counters from [from] onto [to]", divided among them
    /// as the controller likes (see CR 608.2d): for each permanent of `to` but `from` itself,
    /// the controller says how many of the counters not yet given go onto it, zero to all.
    /// Every counter then moves at once. Forgotten Ancient.
    DistributeMovedCounters {
        from: Objects,
        to: Objects,
        kind: CounterKind,
    },
    /// "Move any number of [kind] counters from [from] onto [to]": the ability's controller picks
    /// a permanent of `from` to take one counter from, again and again, until they are done
    /// ([CR 608.2d]), and may stop with zero. All chosen counters move together onto the one
    /// permanent `to` names so replacement effects and "one or more counters" abilities see one
    /// placement. If `to` has left the battlefield or cannot receive `kind` counters, no counter
    /// is removed (see [CR 122.5]). The outcome is the destination permanent and the counters
    /// moved. Aetherborn Marauder.
    ///
    /// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    MoveCountersAmong {
        from: Objects,
        to: Objects,
        kind: CounterKind,
    },
    /// "Move a selected counter or subset of counters from these sources to one destination":
    /// "move a counter from [from] onto [to]" with `one`, else "move any number of counters from
    /// among [from] onto [to]". The ability's controller picks the counters as the instruction is
    /// reached ([CR 608.2d]): a source, where `from` names several, then a kind, where it has
    /// several. Without `one` they may stop before the first. The counters chosen then move
    /// together. The destination is never a source, and a counter that it can't have, or any
    /// where it has left, is not removed ([CR 122.5]). The outcome is the destination and the
    /// counters moved. Agent's Toolkit and Slippery Bogbonder.
    ///
    /// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    MoveChosenCounters {
        from: Objects,
        to: Objects,
        one: bool,
    },
    /// "Choose one counter and give each eligible other object that kind": the controller
    /// chooses one of `from` that has a counter and then a kind on it ([CR 608.2d]), and each
    /// other object `to` names gets one counter of that kind, all at once ([CR 122.1]). With
    /// `absent_only`, only one with no counter of the kind gets it, which is checked after the
    /// choice. Without it the text reads "choose a kind of counter". Aven Courier and
    /// Contractual Safeguard.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    SpreadChosenKind {
        from: Objects,
        to: Objects,
        absent_only: bool,
    },
    /// "For each kind of counter on [among], you may put your choice of [an `instead` counter]
    /// or a counter of that kind on [onto]": each kind that any of `among` has as this applies
    /// is asked about once, however many counters there are, and may be declined ([CR 608.2d]).
    /// The counters chosen are then put together. Bribe Taker.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    SubstituteEachKind {
        among: Objects,
        onto: Objects,
        instead: CounterKind,
    },
    /// "Choose a counter on [to]. Give that permanent or player another counter of that kind":
    /// the kinds present on the one permanent or player `to` names are read at resolution
    /// ([CR 608.2d]). With none, nothing happens. With one, it is given automatically. With two
    /// or more, the ability's controller chooses one. One additional counter of that kind is put
    /// on `to` through the ordinary replacement effects ([CR 122.1]). Animation Module.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    DuplicateCounterKind { to: Recipients },
    /// "Choose a counter on [to]. Remove that counter from that permanent or card or put another
    /// of those counters on it": the kinds present on the one permanent or suspended card `to`
    /// names are read at resolution ([CR 608.2d], [CR 702.62b]). With none, nothing happens. With
    /// one, it is chosen automatically. With two or more, the ability's controller chooses one.
    /// Then the controller chooses whether to remove one counter of that kind or put another
    /// counter of that kind on it (through the ordinary replacement effects on a permanent,
    /// [CR 122.1]). Clockspinning.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 702.62b]: https://yawgatog.com/resources/magic-rules/#R70262b
    AddOrRemoveCounterKind { to: Recipients },
    /// "For each kind of counter on [permanent or player], give that permanent or player another
    /// counter of that kind": gives one additional counter of each kind that the chosen permanent
    /// or player already has as this applies ([CR 122.1]), without raising a proliferate event.
    /// The kinds are read once before any counter is placed so a replacement effect that adds
    /// another kind does not cause an extra counter of that new kind. A target with no counters
    /// is still legal ([CR 115.1d]) and simply gets none; an illegal target gets none
    /// ([CR 608.2b]). Replacements apply once per kind. Skyship Plunderer and Maulfist
    /// Revolutionary.
    ///
    /// [CR 115.1d]: https://yawgatog.com/resources/magic-rules/#R1151d
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 603.6c]: https://yawgatog.com/resources/magic-rules/#R6036c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    AddEachCounterKind { to: Recipients },
    /// "Move any number of [kind] counters from [from] onto [to]": the ability's controller
    /// chooses a number from zero through the number of `kind` counters on `from` as this
    /// resolves ([CR 608.2d]), then moves that many counters of `kind` together ([CR 122.5]).
    /// If either permanent is no longer on the battlefield, both are the same object, or `to`
    /// cannot receive counters of `kind`, neither half happens. Scrounging Bandar.
    ///
    /// With no `kind`, "move any number of counters from [from] onto [to]": the controller
    /// chooses the counters one at a time by their kind, none included, as
    /// [`crate::CounterEffect::MoveSomeCounters`] has them choose at least one. Resourceful Defense.
    ///
    /// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    MoveAnyNumber {
        from: Objects,
        to: Objects,
        kind: Option<CounterKind>,
    },
    /// "They put the same number and kind of counters on [objects]"
    /// ([`super::build::repeat_placed_counters`]): the player the event names, who put the counters
    /// that made the ability trigger, puts as many of each of those kinds on `objects`. They put
    /// them and not the ability's controller (see [CR 122.6a]), so what replaces or triggers on
    /// counters that a player puts reads that player. Bold Plagiarist.
    ///
    /// [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a
    RepeatPlacedCounters(Objects),
    /// "Put [count] +1/+1 counters or charge counters on [a permanent] you control": the
    /// ability's controller chooses one of `objects` and then one of `kinds` as the instruction is
    /// reached ([CR 608.2d]), and that permanent gets `count` counters of the kind
    /// ([CR 122.1]). With a count of zero or no permanent, nothing is asked. Dismantle.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    PutChosenCounterKind {
        objects: &'static Objects,
        kinds: &'static [CounterKind],
        count: &'static Amount,
    },
    /// "Each player puts a [kind] counter on a [permanent `among` accepts] they control and
    /// sacrifices the rest": each of `players` chooses one in turn order, and then all of them put
    /// their counters and sacrifice the others at once ([CR 101.4]). A player who controls one is
    /// asked nothing. The one chosen is no part of "the rest" even if it can't have the counter.
    /// The outcome is the permanents chosen. Promise of Loyalty.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    PutCounterSacrificeRest {
        players: Players,
        among: Filter,
        kind: crate::CounterKind,
    },
    /// "Time travel" ([CR 701.56a](https://yawgatog.com/resources/magic-rules/#R70156a)): each of
    /// these players, the resolving one first, may put or remove one time counter on each permanent
    /// they control with one and each suspended card they own, all at once. Outcome: what changed.
    TimeTravel(Players),
    /// "Put up to X [kind] counters on [objects]", where the limit is worked out as the
    /// instruction is carried out ([`super::CounterEffect::AddCountersUpTo`] with an amount). Clockwork
    /// Beast's limit is the lesser of X and seven less the counters it has.
    PutUpTo {
        objects: Objects,
        kind: crate::CounterKind,
        most: &'static super::Amount,
    },
}
