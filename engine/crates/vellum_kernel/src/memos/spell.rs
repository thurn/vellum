//! What a spell on the stack remembers of how it was cast: its modes and the colors of mana
//! spent on it.
//! Implements: none. Stores facts about a spell for its effect to read as it resolves.

use vellum_card::{CastNumber, ManaColor, ModePicks, Seat};

use super::{Kinds, Layout, Memo, State, Zone};
use crate::fixed::Full;
use crate::layout::{Number, Queue, UnsignedNumber};
use crate::rule_changes::RuleId;

impl<L: Layout> State<L> {
    /// The modes a spell in `slot` was cast or copied with (see CR 601.2b and see CR 707.10).
    pub fn spell_modes(&self, slot: L::Slot) -> ModePicks {
        let modes = |memo| {
            if let Memo::Modes(picks) = memo {
                Some(picks)
            } else {
                None
            }
        };
        self.memos
            .find(Kinds::MODES, slot, modes)
            .unwrap_or_default()
    }

    /// The zone the spell in `slot`, or the spell that became the permanent in `slot`, was cast
    /// from ([`Memo::CastFrom`]; see CR 601.2a), kept only for a spell whose face asks, as
    /// rebound's "if this spell was cast from your hand" does, or in a game with a card that
    /// asks it of a permanent ([`crate::Capability::RemembersCastZone`]).
    /// None for a copy, which was not cast (see CR 707.10), and for a spell that keeps none.
    pub fn cast_from(&self, slot: L::Slot) -> Option<Zone> {
        let zone = |memo| {
            if let Memo::CastFrom(zone) = memo {
                Some(zone)
            } else {
                None
            }
        };
        self.memos.find(Kinds::CAST, slot, zone)
    }

    /// [`State::cast_from`] as "if you cast it from your hand" reads it: none for a spell whose
    /// controller cast it from another player's hand, or took it from the player who cast it from
    /// theirs. The permanent a spell becomes is given what this says of the spell.
    pub fn cast_from_own(&self, slot: L::Slot) -> Option<Zone> {
        let object = self.object(slot);
        self.cast_from(slot).filter(|&zone| {
            zone != Zone::Hand
                || self.spell_taken_from(slot).is_none()
                    && (object.zone() != Zone::Stack
                        || object
                            .owner()
                            .is_none_or(|owner| owner == self.controller(slot)))
        })
    }

    /// The player who cast the spell in `slot`, or put the copy there, if another player controls
    /// it now ([`Memo::SpellTakenFrom`]). None for a spell its first controller controls. With
    /// none taken in the game, one AND.
    #[inline]
    pub fn spell_taken_from(&self, slot: L::Slot) -> Option<Seat> {
        let first = self.memos.find(Kinds::CONTROLLED_BY, slot, taken_from)?;
        (first != self.controller(slot)).then_some(first)
    }

    /// Whether the permanent in `slot` was a spell that any player cast: its controller
    /// ([`State::was_cast`]), or one who then lost control of the spell
    /// ([`Memo::SpellTakenFrom`]).
    #[inline]
    pub fn was_cast_by_anyone(&self, slot: L::Slot) -> bool {
        self.was_cast(slot) || (self.memos.find(Kinds::CONTROLLED_BY, slot, taken_from)).is_some()
    }

    /// The player who cast the spell that became the permanent in `slot`, asked as it enters, before
    /// anyone else can gain control of it. None for one that was not cast, and a game asks only with
    /// [`crate::Capability::RemembersCast`].
    #[cold]
    pub fn caster_of_entrant(&self, slot: L::Slot) -> Option<Seat> {
        if self.was_cast(slot) {
            return Some(self.controller(slot));
        }
        self.memos.find(Kinds::CONTROLLED_BY, slot, taken_from)
    }

    /// Who controls the spell in `slot` once `leaving`, who controls it, has left the game: the
    /// last of its other controllers who is still in the game, whose effect that gave them
    /// control still applies (see [CR 800.4a]). None for a spell nobody took, and where none is left.
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    #[cold]
    #[inline(never)]
    pub fn spell_returns_to(&self, slot: L::Slot, leaving: Seat) -> Option<Seat> {
        (self.memos.of(Kinds::CONTROLLED_BY).iter())
            .filter(|e| e.slot == slot)
            .filter_map(|e| taken_from(e.memo))
            .filter(|&player| player != leaving && self.players().contains(player))
            .last()
    }

    /// Which of the conditions asked of it held as the spell in `slot`, or the spell that became
    /// the permanent in `slot`, became cast
    /// ([`Memo::HeldAsCast`]); none for a copy, which was not cast (see CR 707.10).
    pub fn conditions_held_as_cast(&self, slot: L::Slot) -> u8 {
        let held = |memo| {
            if let Memo::HeldAsCast(held) = memo {
                Some(held)
            } else {
                None
            }
        };
        self.memos.find(Kinds::CAST, slot, held).unwrap_or(0)
    }

    /// How much the amount its face asks for with the bit `asked` was as the spell in `slot`
    /// became cast ([`Memo::AmountAsCast`]); 0 for a copy, which was not cast (see CR 707.10).
    pub(crate) fn counted_as_cast(&self, slot: L::Slot, asked: u8) -> L::Count {
        let counted = |memo| {
            if let Memo::AmountAsCast(bit, amount) = memo
                && bit == asked
            {
                Some(amount)
            } else {
                None
            }
        };
        (self.memos.find(Kinds::CAST, slot, counted)).unwrap_or(L::Count::ZERO)
    }

    /// Whether the object in `slot` is a spell that mana from a permanent with one of the card types
    /// `from` was spent to cast ([`vellum_card::Filter::PaidWithManaFrom`]). A copy was not cast (see
    /// CR 707.10), so it remembers no mana.
    #[cold]
    #[inline(never)]
    pub(crate) fn was_paid_with_mana_from(
        &self,
        t: &crate::table::GameTable,
        slot: L::Slot,
        from: vellum_card::Types,
    ) -> bool {
        self.object(slot).zone == Zone::Stack
            && t.mana_mark(crate::mana_memory::marks::ManaMark::Types(from))
                .is_some_and(|mark| !self.mana_spent_from(slot, mark).is_zero())
    }

    /// Whether the object in `slot` is on the stack and was the spell cast this turn that `number`
    /// says, of every player's or of its caster's ([`Memo::CastOrdinal`]). A copy was not cast (see
    /// CR 707.10), so it remembers no number and is none of them.
    #[cold]
    #[inline(never)]
    pub(crate) fn was_nth_cast(
        &self,
        t: &crate::table::GameTable,
        slot: L::Slot,
        number: CastNumber,
    ) -> bool {
        if self.object(slot).zone != Zone::Stack {
            return false;
        }
        if let CastNumber::ByCasterPaidFrom(n, subtype) = number {
            let Some(mark) = t.mana_mark(crate::mana_memory::marks::ManaMark::Subtype(subtype))
            else {
                return false;
            };
            let Some(caster) = self.controller_or_owner(slot) else {
                return false;
            };
            return !self.mana_spent_from(slot, mark).is_zero()
                && self.spells_paid_from(t, subtype, caster) == L::Count::from(n);
        }
        let nth = |memo| {
            if let Memo::CastOrdinal(in_turn, by_caster) = memo {
                Some((in_turn, by_caster))
            } else {
                None
            }
        };
        (self.memos.find(Kinds::MODES, slot, nth)).is_some_and(
            |(in_turn, by_caster)| match number {
                CastNumber::InTurn(n) => in_turn == L::Count::from(n),
                CastNumber::ByCaster(n) => by_caster == L::Count::from(n),
                CastNumber::ByCasterPaidFrom(_, _)
                | CastNumber::ByCasterMatching(_)
                | CastNumber::ByCasterMatchingAtLeast(_)
                | CastNumber::ByCasterAtLeast(_)
                | CastNumber::InTurnMatching(_) => {
                    unreachable!("the definition check refuses the other numbers of a spell")
                }
            },
        )
    }

    /// The zone other than the stack that the permanent in `slot` was put onto the battlefield
    /// from ([`Memo::EnteredFrom`]), in a game with a card that asks. None for one that
    /// resolved from the stack and for a token, which was in no zone.
    pub fn entered_from(&self, slot: L::Slot) -> Option<Zone> {
        let zone = |memo| {
            if let Memo::EnteredFrom(zone) = memo {
                Some(zone)
            } else {
                None
            }
        };
        self.memos.find(Kinds::CAST, slot, zone)
    }

    /// The number of times the multikicker cost of the spell in `slot` was paid, or of the
    /// spell that became the permanent in `slot` ([`Memo::Kicked`]; see CR 702.33c); 0 without
    /// one. A copy of the spell keeps the count (see CR 707.10).
    pub fn times_kicked(&self, slot: L::Slot) -> L::Count {
        let kicked = |memo| {
            if let Memo::Kicked(times) = memo {
                Some(times)
            } else {
                None
            }
        };
        self.memos
            .find(Kinds::X, slot, kicked)
            .unwrap_or(L::Count::ZERO)
    }

    /// The opponent promised the gift of the spell in `slot`, or of the spell that became the
    /// permanent in `slot` ([`Memo::GiftTo`]; see CR 702.174a). None where no gift was
    /// promised, as for a permanent put onto the battlefield without being cast.
    pub fn gift_to(&self, slot: L::Slot) -> Option<Seat> {
        let gift = |memo| {
            if let Memo::GiftTo(player) = memo {
                Some(player)
            } else {
                None
            }
        };
        self.memos.find(Kinds::CONTROLLED_BY, slot, gift)
    }

    /// The colors of mana spent to cast the spell in `slot` ([`Memo::ColorsSpent`]), a bit per
    /// color; 0 for a copy, which was not cast (see CR 707.10). With no spell in the game that
    /// remembers them, one AND.
    #[inline]
    pub fn colors_spent(&self, slot: L::Slot) -> u8 {
        let colors = |memo| {
            if let Memo::ColorsSpent(colors) = memo {
                Some(colors)
            } else {
                None
            }
        };
        self.memos
            .find(Kinds::MANA_SPENT, slot, colors)
            .unwrap_or(0)
    }

    /// The colors of mana spent to cast the spell in `slot`, or the spell that became the
    /// permanent there, a bit per color: a permanent remembers how much of each color was spent
    /// ([`Memo::ColorSpent`]) in a game with an ability that counts them as it enters
    /// ([`vellum_card::Ability::counts_colors_as_it_enters`]).
    pub fn colors_spent_on(&self, slot: L::Slot) -> u8 {
        let colors = self.colors_spent(slot);
        if colors != 0 {
            return colors;
        }
        (ManaColor::ALL.iter().enumerate())
            .filter(|&(_, &color)| color != ManaColor::Colorless)
            .filter(|&(_, &color)| self.color_spent(slot, color) != 0)
            .fold(0, |colors, (k, _)| colors | 1 << k)
    }

    /// How many Phyrexian symbols of the cost of the spell in `slot` its player paid life for as
    /// they cast it ([`Memo::PhyrexianLife`]); 0 for a copy, which was not cast (see CR 707.10),
    /// and for an object that is no spell.
    pub fn phyrexian_life_paid(&self, slot: L::Slot) -> u8 {
        let paid = |memo| {
            if let Memo::PhyrexianLife(symbols) = memo {
                Some(symbols)
            } else {
                None
            }
        };
        self.memos.find(Kinds::MANA_SPENT, slot, paid).unwrap_or(0)
    }

    /// Adds `colors`, a bit per color of mana just spent paying for the spell in `slot`, to
    /// those it remembers ([`Memo::ColorsSpent`]): a manual payment spends one mana at a time.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn add_colors_spent(&mut self, slot: L::Slot, colors: u8) -> Result<(), Full> {
        if colors == 0 {
            return Ok(());
        }
        let had = self.colors_spent(slot);
        if had == 0 {
            return self.remember(slot, Memo::ColorsSpent(colors));
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot && matches!(e.memo, Memo::ColorsSpent(_)) {
                e.memo = Memo::ColorsSpent(had | colors);
            }
        }
        Ok(())
    }

    /// How many times the caster of the spell in `slot` paid its cost at `index` among those that
    /// may be paid any number of times ([`Memo::TimesPaid`]), 0 if never.
    pub fn times_paid(&self, slot: L::Slot, index: u8) -> L::Count {
        self.all_times_paid(slot)
            .find_map(|(at, times)| (at == index).then_some(times))
            .unwrap_or(L::Count::ZERO)
    }

    /// How many times the caster of the spell in `slot` paid costs that may be paid any number of
    /// times ([`Memo::TimesPaid`]), all of them together.
    pub fn times_paid_total(&self, slot: L::Slot) -> u64 {
        self.all_times_paid(slot)
            .fold(0, |total, (_, times)| total.saturating_add(times.to_u64()))
    }

    /// Each cost that the caster of the spell in `slot` paid any number of times, by its index,
    /// with the number ([`Memo::TimesPaid`]).
    pub fn all_times_paid(&self, slot: L::Slot) -> impl Iterator<Item = (u8, L::Count)> + '_ {
        let paid = |e: &super::Remembered<L>| {
            if let Memo::TimesPaid(index, times) = e.memo {
                Some((e.slot, index, times))
            } else {
                None
            }
        };
        vellum_card::OneAtATime(
            (self.memos.of(Kinds::X).iter())
                .filter_map(paid)
                .filter(move |&(of, ..)| of == slot)
                .map(|(_, index, times)| (index, times)),
        )
    }

    /// Makes the spell in `slot` remember one more payment of its cost at `index`
    /// ([`Memo::TimesPaid`]).
    #[cold]
    #[inline(never)]
    pub fn add_time_paid(&mut self, slot: L::Slot, index: u8) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::TimesPaid(at, had) = &mut e.memo
                && *at == index
            {
                *had = (had.to_u64().checked_add(1))
                    .and_then(L::Count::try_from_u64)
                    .ok_or_else(Full::here)?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::TimesPaid(index, L::Count::from(1_u8)))
    }

    /// Adds `count` paid counters of `counter` to the spell in `slot`
    /// ([`Memo::PaidCounters`]), accumulating across multiple payments of the same kind.
    #[cold]
    #[inline(never)]
    pub fn add_paid_counters(
        &mut self,
        slot: L::Slot,
        counter: vellum_card::CounterKind,
        count: L::Count,
    ) -> Result<(), Full> {
        if count.is_zero() {
            return Ok(());
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::PaidCounters(kind, had) = e.memo
                && kind == counter
            {
                let total = had
                    .to_u64()
                    .checked_add(count.to_u64())
                    .and_then(L::Count::try_from_u64)
                    .ok_or_else(Full::here)?;
                e.memo = Memo::PaidCounters(kind, total);
                return Ok(());
            }
        }
        self.remember(slot, Memo::PaidCounters(counter, count))
    }

    /// The total extra mana paid for counters on the spell in `slot` ([`Memo::PaidCounters`]).
    #[inline]
    pub fn paid_counters_total(&self, slot: L::Slot) -> u64 {
        if self.memos.kinds.0 & Kinds::MANA_SPENT == 0 {
            return 0;
        }
        let mut total = 0u64;
        for e in self.memos.entries.as_slice() {
            if e.slot == slot
                && let Memo::PaidCounters(_, count) = e.memo
            {
                total = total.saturating_add(count.to_u64());
            }
        }
        total
    }

    /// Every `(counter, count)` paid as an additional cost for the spell in `slot`.
    pub fn paid_counters(
        &self,
        slot: L::Slot,
    ) -> impl Iterator<Item = (vellum_card::CounterKind, L::Count)> + '_ {
        let slice = if self.memos.kinds.0 & Kinds::MANA_SPENT == 0 {
            &[]
        } else {
            self.memos.entries.as_slice()
        };
        slice.iter().filter_map(move |e| {
            if let Memo::PaidCounters(counter, count) = e.memo
                && e.slot == slot
            {
                Some((counter, count))
            } else {
                None
            }
        })
    }

    /// Adds one payment to a granted replicate of the spell in `slot`
    /// ([`Memo::GrantedReplicate`]), or makes the spell remember the first one. It serves to try
    /// what one more payment costs, which is the same for every instance, so it names no giver.
    #[cold]
    #[inline(never)]
    pub fn add_granted_replicate(&mut self, slot: L::Slot) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::GrantedReplicate(had, _) = &mut e.memo
            {
                *had = (had.to_u64().checked_add(1))
                    .and_then(L::Count::try_from_u64)
                    .ok_or_else(Full::here)?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::GrantedReplicate(L::Count::from(1_u8), None))
    }

    /// The total number of times granted replicate was paid on the spell in `slot`
    /// ([`Memo::GrantedReplicate`]).
    #[inline]
    pub fn granted_replicate_total(&self, slot: L::Slot) -> u64 {
        if self.memos.kinds.0 & Kinds::CONVOKED == 0 {
            return 0;
        }
        (self.granted_replicates(slot))
            .fold(0, |total, (count, _)| total.saturating_add(count.to_u64()))
    }

    /// Each separate granted replicate payment count on the spell in `slot`, with the permanent
    /// that gives the instance paid for, if one does ([`Memo::GrantedReplicate`]).
    pub fn granted_replicates(
        &self,
        slot: L::Slot,
    ) -> impl Iterator<Item = (L::Count, Option<L::Slot>)> + '_ {
        (self.memos.of(Kinds::CONVOKED).iter()).filter_map(move |e| {
            if let Memo::GrantedReplicate(count, giver) = e.memo
                && e.slot == slot
            {
                Some((count, giver))
            } else {
                None
            }
        })
    }

    /// Has the spell in `slot` remember that `times` more of its granted replicate payments are of
    /// the written cost of `rule` ([`Memo::GrantedReplicateCost`]).
    ///
    /// # Errors
    ///
    /// If the memo store or the count has no room.
    #[cold]
    #[inline(never)]
    pub fn add_written_replicate(
        &mut self,
        slot: L::Slot,
        rule: RuleId,
        times: L::Count,
    ) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::GrantedReplicateCost(of, had) = &mut e.memo
                && *of == rule
            {
                *had = had.checked_add(times).ok_or_else(Full::here)?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::GrantedReplicateCost(rule, times))
    }

    /// Each rule change whose written replicate cost was paid for the spell in `slot`, with how many
    /// times ([`Memo::GrantedReplicateCost`]).
    pub fn written_replicates(
        &self,
        slot: L::Slot,
    ) -> impl Iterator<Item = (RuleId, L::Count)> + '_ {
        (self.memos.of(Kinds::MANA_SPENT).iter()).filter_map(move |e| {
            if let Memo::GrantedReplicateCost(rule, count) = e.memo
                && e.slot == slot
            {
                Some((rule, count))
            } else {
                None
            }
        })
    }

    /// How many of the Phyrexian symbols that the granted replicate costs of the spell in `slot`
    /// repeat are paid with life ([`Memo::GrantedReplicateLife`]).
    #[inline]
    pub fn granted_replicate_life(&self, slot: L::Slot) -> u8 {
        let symbols = |memo: Memo<L>| {
            if let Memo::GrantedReplicateLife(symbols) = memo {
                Some(symbols)
            } else {
                None
            }
        };
        self.memos
            .find(Kinds::MANA_SPENT, slot, symbols)
            .unwrap_or(0)
    }

    /// Has the spell in `slot` remember that `symbols` of those symbols are paid with life, in place
    /// of the number it remembered ([`State::granted_replicate_life`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn set_granted_replicate_life(&mut self, slot: L::Slot, symbols: u8) -> Result<(), Full> {
        let done = (self.memos)
            .end(|e| e.slot != slot || !matches!(e.memo, Memo::GrantedReplicateLife(_)));
        self.settle_ended(done);
        if symbols == 0 {
            return Ok(());
        }
        self.remember(slot, Memo::GrantedReplicateLife(symbols))
    }

    /// How many permanents other permanents add to the cost of the spell in `slot`
    /// ([`Memo::AddedParts`]).
    #[cold]
    #[inline(never)]
    pub fn parts_added_to_spell(&self, slot: L::Slot) -> u8 {
        let count = |memo: Memo<L>| {
            if let Memo::AddedParts(count) = memo {
                Some(count)
            } else {
                None
            }
        };
        self.memos.find(Kinds::MANA_SPENT, slot, count).unwrap_or(0)
    }

    /// Has the spell in `slot` remember that `count` permanents, never 0, are added to its cost as
    /// that cost is locked in ([`State::parts_added_to_spell`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn lock_added_parts(&mut self, slot: L::Slot, count: u8) -> Result<(), Full> {
        self.remember(slot, Memo::AddedParts(count))
    }

    /// The total amount of mana spent to cast the spell in `slot`, or the spell that became
    /// the permanent in `slot` ([`Memo::ManaSpent`]); 0 for a copy (see CR 707.10) or a spell
    /// cast without spending mana. With no spell or permanent remembering mana spent, one AND.
    #[inline]
    pub fn mana_spent(&self, slot: L::Slot) -> u32 {
        let spent = |memo: Memo<L>| {
            if let Memo::ManaSpent(total) = memo {
                Some(total.to_u32_saturating())
            } else {
                None
            }
        };
        self.memos.find(Kinds::MANA_SPENT, slot, spent).unwrap_or(0)
    }

    /// The amount of mana of `color` spent to cast the spell in `slot`, or the spell that
    /// became the permanent in `slot` ([`Memo::ColorSpent`]); 0 if none was spent or for a
    /// copy. With no spell or permanent remembering mana spent, one AND.
    #[inline]
    pub fn color_spent(&self, slot: L::Slot, color: ManaColor) -> u32 {
        let spent = |memo: Memo<L>| {
            if let Memo::ColorSpent(c, count) = memo
                && c == color
            {
                Some(count.to_u32_saturating())
            } else {
                None
            }
        };
        self.memos.find(Kinds::MANA_SPENT, slot, spent).unwrap_or(0)
    }

    /// Adds `total` to the total mana remembered as spent to cast `slot`
    /// ([`Memo::ManaSpent`]): accumulates across manual one-at-a-time payments, and writes
    /// nothing when `total == 0`.
    ///
    /// # Errors
    ///
    /// If the memo store has no room, or the accumulated total exceeds `u32::MAX` or `L::Count`.
    #[cold]
    #[inline(never)]
    pub fn add_mana_spent(&mut self, slot: L::Slot, total: u32) -> Result<(), Full> {
        if total == 0 {
            return Ok(());
        }
        let had = self.mana_spent(slot);
        let sum = had.checked_add(total).ok_or(Full::here())?;
        let count = L::Count::try_from_u64(u64::from(sum)).ok_or(Full::here())?;
        if had == 0 {
            return self.remember(slot, Memo::ManaSpent(count));
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot && matches!(e.memo, Memo::ManaSpent(_)) {
                e.memo = Memo::ManaSpent(count);
            }
        }
        Ok(())
    }

    /// Adds `count` to the mana of `color` remembered as spent to cast `slot`
    /// ([`Memo::ColorSpent`]): accumulates across manual one-at-a-time payments, and writes
    /// nothing when `count == 0`.
    ///
    /// # Errors
    ///
    /// If the memo store has no room, or the accumulated count exceeds `u32::MAX` or `L::Count`.
    #[cold]
    #[inline(never)]
    pub fn add_color_spent(
        &mut self,
        slot: L::Slot,
        color: ManaColor,
        count: u32,
    ) -> Result<(), Full> {
        if count == 0 {
            return Ok(());
        }
        let had = self.color_spent(slot, color);
        let sum = had.checked_add(count).ok_or(Full::here())?;
        let stored = L::Count::try_from_u64(u64::from(sum)).ok_or(Full::here())?;
        if had == 0 {
            return self.remember(slot, Memo::ColorSpent(color, stored));
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::ColorSpent(c, _) = e.memo
                && c == color
            {
                e.memo = Memo::ColorSpent(color, stored);
            }
        }
        Ok(())
    }

    /// How much of the mana spent to cast the spell in `slot`, or the spell that became the
    /// permanent in `slot`, was made by a permanent of the subtype whose mark has the number
    /// `mark` ([`Memo::ManaSpentFrom`]); 0 for a copy (see CR 707.10) and for a permanent that
    /// was not cast.
    #[inline]
    pub fn mana_spent_from(&self, slot: L::Slot, mark: u8) -> L::Count {
        let spent = |memo: Memo<L>| {
            if let Memo::ManaSpentFrom(m, count) = memo
                && m == mark
            {
                Some(count)
            } else {
                None
            }
        };
        (self.memos.find(Kinds::MANA_SPENT, slot, spent)).unwrap_or(L::Count::ZERO)
    }

    /// Adds `count` to the mana with the mark numbered `mark` remembered as spent to cast `slot`
    /// ([`Memo::ManaSpentFrom`]): a payment spends its mana a source at a time.
    ///
    /// # Errors
    ///
    /// If the memo store has no room, or the sum exceeds `L::Count`.
    #[cold]
    #[inline(never)]
    pub fn add_mana_spent_from(
        &mut self,
        slot: L::Slot,
        mark: u8,
        count: L::Count,
    ) -> Result<(), Full> {
        if count.is_zero() {
            return Ok(());
        }
        let had = self.mana_spent_from(slot, mark);
        let sum = had.checked_add(count).ok_or(Full::here())?;
        if had.is_zero() {
            return self.remember(slot, Memo::ManaSpentFrom(mark, sum));
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot && matches!(e.memo, Memo::ManaSpentFrom(m, _) if m == mark) {
                e.memo = Memo::ManaSpentFrom(mark, sum);
            }
        }
        Ok(())
    }

    /// How many creatures convoked the spell in `slot`, or the spell that became the permanent
    /// in `slot`, those that have since left the battlefield among them ([`Memo::ConvokedBy`];
    /// see CR 702.51a); 0 for a permanent that no spell became. A copy of the spell has the
    /// original's ([`State::copy_what_paid`]). Kept only in a game with
    /// [`crate::Capability::ReadsConvokers`].
    #[inline]
    pub fn convoked_by(&self, slot: L::Slot) -> L::Count {
        let creatures = |memo| {
            if let Memo::ConvokedBy(creatures) = memo {
                Some(creatures)
            } else {
                None
            }
        };
        (self.memos.find(Kinds::MANA_SPENT, slot, creatures)).unwrap_or(L::Count::ZERO)
    }

    /// The toughness of the creature sacrificed for the emerge cost of the spell in `slot`, or of
    /// the spell that became the permanent in `slot`, as it last existed on the battlefield
    /// ([`Memo::EmergeToughness`]; see CR 702.119a); 0 where it had none and for a permanent that
    /// no spell became. A copy of the spell has the original's ([`State::copy_what_paid`]). Kept
    /// only in a game with [`crate::Capability::ReadsEmergeToughness`].
    pub fn emerge_toughness(&self, slot: L::Slot) -> L::Count {
        let toughness = |memo| {
            if let Memo::EmergeToughness(toughness) = memo {
                Some(toughness)
            } else {
                None
            }
        };
        (self.memos.find(Kinds::MANA_SPENT, slot, toughness)).unwrap_or(L::Count::ZERO)
    }

    /// Counts one more creature that convoked the spell in `slot` ([`Memo::ConvokedBy`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room, or the sum exceeds `L::Count`.
    #[cold]
    #[inline(never)]
    pub fn count_convoker(&mut self, slot: L::Slot) -> Result<(), Full> {
        let had = self.convoked_by(slot);
        let sum = had.checked_add(L::Count::from(1)).ok_or(Full::here())?;
        if had.is_zero() {
            return self.remember(slot, Memo::ConvokedBy(sum));
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot && matches!(e.memo, Memo::ConvokedBy(_)) {
                e.memo = Memo::ConvokedBy(sum);
            }
        }
        Ok(())
    }

    /// The number that abilities of the spell in `slot` have kept for it, as how many permanents
    /// they sacrificed or what the cards they revealed add up to
    /// ([`Memo::NumberForSpell`]), 0 for a copy of the spell and for an object that is no spell.
    pub fn number_for_spell(&self, slot: L::Slot) -> L::Count {
        let count = |memo| {
            if let Memo::NumberForSpell(count) = memo {
                Some(count)
            } else {
                None
            }
        };
        (self.memos.find(Kinds::MANA_SPENT, slot, count)).unwrap_or(L::Count::ZERO)
    }

    /// Adds `more` to the number kept for the spell in `slot` ([`Memo::NumberForSpell`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room, or the sum exceeds `L::Count`.
    #[cold]
    #[inline(never)]
    pub fn add_number_for_spell(&mut self, slot: L::Slot, more: L::Count) -> Result<(), Full> {
        if more.is_zero() {
            return Ok(());
        }
        let had = self.number_for_spell(slot);
        let sum = had.checked_add(more).ok_or(Full::here())?;
        if had.is_zero() {
            return self.remember(slot, Memo::NumberForSpell(sum));
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot && matches!(e.memo, Memo::NumberForSpell(_)) {
                e.memo = Memo::NumberForSpell(sum);
            }
        }
        Ok(())
    }
}

/// The player a [`Memo::SpellTakenFrom`] names.
fn taken_from<L: Layout>(memo: Memo<L>) -> Option<Seat> {
    if let Memo::SpellTakenFrom(player) = memo {
        Some(player)
    } else {
        None
    }
}
