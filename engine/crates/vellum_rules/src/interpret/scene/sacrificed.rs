//! What a resolution keeps of the permanents it sacrificed ([`vellum_card::Objects::Sacrificed`]).
//!
//! Implements: none. Reads for later instructions what `scene.rs` keeps under CR 608.2h.
//! It also finds the card that a cost sacrificed, by the rule `scene.rs` finds a moved source by.

use vellum_card::{Amount, CounterKind, Filter, Objects, Stat, Types, Zone};
use vellum_kernel::Number as _;
use vellum_kernel::filter::{creature_types, subtypes_share_creature_type};
use vellum_kernel::subtypes::GameSubtypes;

use super::Scene;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::ObjectRef;

/// What the last instruction to sacrifice anything sacrificed ([`vellum_card::Objects::Sacrificed`]): the
/// objects it became, and the totals of its numbers as it last was on the battlefield (see
/// CR 608.2h).
#[derive(Clone, Debug)]
pub(crate) struct Sacrificed<L: Layout> {
    pub(crate) objects: Bitboard<L::Slot>,
    /// The permanents as they were on the battlefield, each with its X, where their last-known
    /// information was recorded ([`crate::interpret::Run::sacrificing`]).
    pub(crate) departed: Vec<(ObjectRef<L>, L::Count)>,
    /// The same permanents, each with how many it stood for, as a stack of tokens is several
    /// ([`vellum_card::Amount::SacrificedMatching`]).
    pub(crate) refs: Vec<(ObjectRef<L>, u64)>,
    /// The permanents sacrificed, counting each merged permanent once.
    pub(crate) count: u64,
    power: i64,
    toughness: i64,
    mana_value: i64,
    /// The greatest power, toughness and mana value among them, or `None` with none.
    greatest: [Option<i64>; 3],
    /// The total number of colors they had.
    colors: i64,
    /// The card types and subtypes each of them had.
    types: Vec<(Types, GameSubtypes)>,
    /// How many counters of each kind were on them, a row for each permanent and kind.
    counters: Vec<(CounterKind, i64)>,
}

impl<L: Layout> Scene<'_, L> {
    /// The permanents in `slots`, about to be sacrificed, as [`vellum_card::Objects::Sacrificed`] reads them
    /// afterward (see CR 608.2h).
    pub(crate) fn sacrificing(&self, slots: Bitboard<L::Slot>) -> Sacrificed<L> {
        let copies = |tokens| i64::try_from(tokens).unwrap_or(i64::MAX);
        let total = |of: &dyn Fn(L::Slot) -> i64| {
            self.s.each_token(slots).fold(0i64, |sum, slot, tokens| {
                sum.saturating_add(of(slot).saturating_mul(copies(tokens)))
            })
        };
        let greatest = |of: &dyn Fn(L::Slot) -> i64| {
            slots.one_per_stack().fold(None, |most: Option<i64>, slot| {
                Some(most.map_or(of(slot), |most| most.max(of(slot))))
            })
        };
        Sacrificed {
            greatest: [
                greatest(&|slot| self.s.power(self.t, slot).to_i64()),
                greatest(&|slot| self.s.toughness(self.t, slot).to_i64()),
                greatest(&|slot| {
                    i64::try_from(self.s.mana_value(self.t, slot)).unwrap_or(i64::MAX)
                }),
            ],
            objects: slots,
            departed: Vec::new(),
            refs: Vec::new(),
            count: self.s.each_token(slots).count(),
            power: total(&|slot| self.s.power(self.t, slot).to_i64()),
            toughness: total(&|slot| self.s.toughness(self.t, slot).to_i64()),
            mana_value: total(&|slot| {
                i64::try_from(self.s.mana_value(self.t, slot)).unwrap_or(i64::MAX)
            }),
            colors: total(&|slot| i64::from(self.s.colors(self.t, slot).0.count_ones())),
            types: slots.one_per_stack().fold(Vec::new(), |mut all, slot| {
                let d = self.s.derived(slot);
                all.push((d.types, d.subtypes));
                all
            }),
            counters: self
                .s
                .each_token(slots)
                .fold(Vec::new(), |mut all, slot, tokens| {
                    let held = self.s.counters(slot);
                    all.extend(
                        held.iter()
                            .map(|(kind, n)| (kind, n.to_i64().saturating_mul(copies(tokens)))),
                    );
                    all
                }),
        }
    }

    /// "The greatest [stat] among creatures sacrificed this way", each as it last was on the
    /// battlefield (see CR 608.2h), and 0 with none.
    #[cold]
    #[inline(never)]
    pub(super) fn greatest_sacrificed(&self, stat: Stat) -> i64 {
        let index = match stat {
            Stat::Power => 0,
            Stat::Toughness => 1,
            Stat::ManaValue => 2,
            // No amount asks the greatest of these.
            Stat::PowerPlusToughness
            | Stat::BasePower
            | Stat::BaseToughness
            | Stat::PowerParity => return 0,
        };
        (self.registers.sacrificed.as_ref())
            .and_then(|kept| kept.greatest[index])
            .unwrap_or(0)
    }

    /// "The sacrificed card" of a cost ([`vellum_card::Objects::Paid`]): the object the cost took,
    /// or the new object it became in the public zone the cost moved it to (see [CR 400.7j]): "If
    /// the cost of a spell or ability causes an object to move to a public zone, that spell or
    /// ability's effects can find that object." That is the graveyard, or exile when a replacement
    /// effect sent it there. A token that ceased to exist and a card that has moved again since
    /// are not found. `paid` is the expression that names it.
    ///
    /// [CR 400.7j]: https://yawgatog.com/resources/magic-rules/#R4007j
    #[cold]
    #[inline(never)]
    pub(crate) fn paid_card(&self, paid: Objects) -> Bitboard<L::Slot> {
        let Some(object) = self.paid_object().filter(|_| self.paid_gone()) else {
            return self.objects(paid);
        };
        // One merged or melded permanent is several cards in exile (see CR 731.3c).
        let exiled = self
            .s
            .each_token(self.found_in(object, Zone::Exile))
            .sole()
            .map_or(Bitboard::EMPTY, |slot| self.s.exiled_together(slot));
        exiled | self.found_in(object, Zone::Graveyard)
    }

    /// Whether `mine`, the subtypes of an object, have a creature type in common with each object
    /// that the ability's cost took (see CR 205.3m), which need not share one with each other. One
    /// that has left is read as it last existed (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(in crate::interpret) fn shares_creature_type_with_each_paid(
        &self,
        mine: GameSubtypes,
    ) -> bool {
        let shares = |paid: ObjectRef<L>| {
            let theirs = if self.s.is_current(paid) {
                Some(creature_types(self.s, self.t, paid.slot))
            } else {
                (self.s.last_known(paid)).map(|row| row.derived.subtypes)
            };
            theirs.is_some_and(|theirs| subtypes_share_creature_type(self.t, mine, theirs))
        };
        let mut taken = self.s.each_carried(self.subject.info).peekable();
        taken.peek().is_some() && taken.all(shares)
    }

    /// What the last instruction to sacrifice anything sacrificed, where it is now.
    pub(super) fn sacrificed_objects(&self) -> Bitboard<L::Slot> {
        (self.registers.sacrificed.as_ref()).map_or(Bitboard::EMPTY, |kept| kept.objects)
    }

    /// The card types that what the last instruction to sacrifice anything sacrificed had before
    /// the sacrifice (see CR 608.2h), or none when nothing was sacrificed.
    pub(in crate::interpret) fn sacrificed_types(&self) -> Types {
        (self.registers.sacrificed.as_ref()).map_or(Types::NONE, |kept| {
            (kept.types.iter()).fold(Types::NONE, |all, &(types, _)| all.union(types))
        })
    }

    /// Whether each permanent that the last instruction to sacrifice anything sacrificed passes
    /// `filter`: "if a nonland permanent is sacrificed this way". Its card types are those it had
    /// before the sacrifice (see CR 608.2h), so a double-faced card sacrificed as a land is one
    /// although its front face in the graveyard is not. Anything else is asked of what it became.
    #[cold]
    #[inline(never)]
    pub(super) fn sacrificed_are(&self, filter: Filter) -> bool {
        let Some(kept) = self.registers.sacrificed.as_ref() else {
            return false;
        };
        if let Filter::Types(kind) = filter {
            return kept.types.iter().all(|&(types, _)| types.intersects(kind));
        }
        if let Filter::Not(&Filter::Types(kind)) = filter {
            return kept.types.iter().all(|&(types, _)| !types.intersects(kind));
        }
        if let Filter::SubtypeWord(word) = filter {
            let subtype = word.printed();
            return !kept.types.is_empty()
                && kept
                    .types
                    .iter()
                    .all(|&(_, subtypes)| subtypes.contains(self.t.subtypes(), subtype));
        }
        !kept.objects.is_empty() && self.passing(kept.objects, filter) == kept.objects
    }

    /// `amount`, a number of [`vellum_card::Objects::Sacrificed`], as it was before the sacrifice (see
    /// CR 608.2h), or zero when nothing was sacrificed.
    #[cold]
    #[inline(never)]
    pub(super) fn sacrificed_number(&self, amount: Amount) -> i64 {
        let Some(kept) = self.registers.sacrificed.as_ref() else {
            return 0;
        };
        if let Amount::Power(_) = amount {
            return kept.power;
        }
        if let Amount::Toughness(_) = amount {
            return kept.toughness;
        }
        if let Amount::ManaValue(_) = amount {
            return kept.mana_value;
        }
        if let Amount::ColorsOf(_) = amount {
            return kept.colors;
        }
        // The counters of one kind, or else of every kind.
        let of = if let Amount::Counters(_, kind) = amount {
            Some(kind)
        } else {
            debug_assert!(matches!(amount, Amount::AllCounters(_)));
            None
        };
        (kept.counters.iter())
            .filter(|&&(kind, _)| of.is_none_or(|of| of == kind))
            .fold(0i64, |sum, &(_, n)| sum.saturating_add(n))
    }

    /// Whether `row` says of its permanent what `filter` asks: its card types, supertypes,
    /// subtypes, colors, whether it was multicolored, modified, suspected or a token, and who
    /// controlled it.
    pub(super) fn was_kind(
        &self,
        row: &vellum_kernel::state::LastKnown<L>,
        filter: Filter,
    ) -> bool {
        if let Filter::Types(types) = filter {
            row.derived.types.intersects(types)
        } else if let Filter::Supertypes(supertypes) = filter {
            row.derived.supertypes.intersects(supertypes)
        } else if let Filter::SubtypeWord(word) = filter {
            (row.derived.subtypes).contains(self.t.subtypes(), word.read(&self.words()))
        } else if let Filter::ColorWords(colors) = filter {
            row.derived.colors.intersects(colors.read(&self.words()))
        } else if matches!(filter, Filter::Multicolored) {
            row.derived.colors.is_multicolored()
        } else if matches!(filter, Filter::Modified) {
            row.was_modified()
        } else if matches!(filter, Filter::Suspected) {
            row.was_suspected()
        } else if matches!(filter, Filter::Token) {
            row.is_token()
        } else if let Filter::Whose(players) = filter {
            self.players(*players).contains(row.derived.controller)
        } else if let Filter::Not(filter) = filter {
            !self.was_kind(row, *filter)
        } else if let Filter::All(filters) = filter {
            filters.iter().all(|&f| self.was_kind(row, f))
        } else if let Filter::AnyOf(filters) = filter {
            filters.iter().any(|&f| self.was_kind(row, f))
        } else {
            unreachable!("the card's check refuses another filter of what a cost took")
        }
    }

    /// Each object of the group that the ability's cost took ([`State::record_paid_group`]),
    /// while it is the object it was (see CR 400.7).
    #[cold]
    #[inline(never)]
    pub(super) fn paid_group_slots(&self) -> Bitboard<L::Slot> {
        self.s
            .each_carried(self.subject.info)
            .filter_map(|paid| self.s.current(paid))
            .map(|paid| paid.reference().slot)
            .collect()
    }

    /// Cards that paying this ability's own cost moved to exile
    /// ([`vellum_card::Objects::ExiledForThisCost`]), while each is still that same object in
    /// exile (see CR 400.7).
    pub(super) fn exiled_for_this_cost(&self) -> Bitboard<L::Slot> {
        let slots = if self.subject.info.carries_group() {
            self.paid_group_slots()
        } else {
            self.paid_object()
                .and_then(|paid| self.s.current(paid))
                .map_or(Bitboard::EMPTY, |paid| {
                    Bitboard::single(paid.reference().slot)
                })
        };
        slots.filter(|slot| self.s.object(slot).zone() == Zone::Exile)
    }
}
