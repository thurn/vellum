//! "If a Pirate was exiled this way", "if a land was destroyed this way": what permanents an
//! instruction moved were.
//!
//! Implements: none. The rule is CR 608.2h, see `scene`.

use super::Scene;
use super::amounts::known_mana_value;
use crate::layout::Layout;
use crate::state::ObjectRef;
use vellum_card::{Amount, Filter, Players};
use vellum_kernel::Number as _;

impl<L: Layout> Scene<'_, L> {
    /// Whether any permanent of `refs` passed `filter` as it last existed (see CR 608.2h):
    /// "the effect uses the object's last known information."
    pub(super) fn any_was(&self, refs: &[(ObjectRef<L>, u64)], filter: Filter) -> bool {
        refs.iter().any(|&(object, _)| {
            (self.s.last_known(object)).is_some_and(|row| self.was_kind(row, filter))
        })
    }

    /// [`Amount::DestroyedMatching`], [`Amount::SacrificedMatching`] and
    /// [`Amount::PowerExiledMatching`]: of the permanents this resolution destroyed or exiled, or
    /// that its last instruction to sacrifice anything sacrificed, that the filter matched as they last existed, how many there
    /// were or their total power, each token of a stack for itself (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(super) fn left_matching(&self, amount: Amount) -> i64 {
        if amount == Amount::ManaValueDestroyed {
            return self.mana_value_destroyed();
        }
        let (refs, filter, power) = if let Amount::DestroyedMatching(filter) = amount {
            (&self.registers.destroyed_refs, filter, false)
        } else if let Amount::SacrificedMatching(filter) = amount {
            let Some(kept) = self.registers.sacrificed.as_ref() else {
                return 0;
            };
            (&kept.refs, filter, false)
        } else if let Amount::PowerExiledMatching(filter) = amount {
            (&self.registers.exiled_permanents, filter, true)
        } else {
            unreachable!("only the amounts of what matched as it left come here")
        };
        (refs.iter())
            .filter_map(|&(object, tokens)| Some((self.s.last_known(object)?, tokens)))
            .filter(|&(row, _)| self.was_kind(row, *filter))
            .fold(0i64, |sum, (row, tokens)| {
                let each = if power { row.derived.power.to_i64() } else { 1 };
                let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
                sum.saturating_add(each.saturating_mul(tokens))
            })
    }

    /// The total toughness of the permanents the last instruction to sacrifice anything
    /// sacrificed that `filter` matched as they last existed, its
    /// [`vellum_card::Filter::Whose`] asking who controlled each then (see CR 608.2h): "the
    /// effect uses the object's last known information." Each token of a stack counts.
    #[cold]
    #[inline(never)]
    pub(super) fn toughness_sacrificed_matching(&self, filter: Filter) -> i64 {
        let Some(kept) = self.registers.sacrificed.as_ref() else {
            return 0;
        };
        (kept.refs.iter())
            .filter_map(|&(object, tokens)| Some((self.s.last_known(object)?, tokens)))
            .filter(|&(row, _)| self.was_kind(row, filter))
            .fold(0i64, |sum, (row, tokens)| {
                let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
                sum.saturating_add(row.derived.toughness.to_i64().saturating_mul(tokens))
            })
    }

    /// The total power of what was exiled for `players` and is still in exile
    /// ([`vellum_card::Objects::MovedForPlayer`]), each permanent's as it last was on the
    /// battlefield (see CR 608.2h): "the effect uses the object's last known information."
    #[cold]
    #[inline(never)]
    pub(super) fn power_moved_for(&self, players: Players) -> i64 {
        let cards = self.moved_for(self.players(players));
        (self.registers.exiled_permanents.iter())
            .filter(|(object, _)| cards.contains(object.slot))
            .filter_map(|&(object, _)| self.s.last_known(object))
            .fold(0i64, |sum, row| {
                sum.saturating_add(row.derived.power.to_i64())
            })
    }

    /// [`Amount::ManaValueDestroyed`]: the mana values that the destroyed permanents last had,
    /// each token of a stack for itself (see CR 608.2h).
    fn mana_value_destroyed(&self) -> i64 {
        (self.registers.destroyed_refs.iter())
            .filter_map(|&(object, tokens)| Some((self.s.last_known(object)?, tokens)))
            .fold(0i64, |sum, (row, tokens)| {
                let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
                sum.saturating_add(known_mana_value(self.t, row).saturating_mul(tokens))
            })
    }
}
