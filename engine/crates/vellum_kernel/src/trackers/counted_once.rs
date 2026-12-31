//! How many permanents did something this turn, each counted once however often it did: the sources
//! that dealt a player combat damage and the creatures a player attacked with.
//!
//! The count is the player's, so what becomes of a permanent afterwards changes nothing. The
//! permanent remembers that it was counted ([`Met`]), and an object that leaves the battlefield and
//! returns is a new one that remembers nothing (see CR 400.7).
//!
//! Implements: none. Counts what the combat and damage rules of `vellum_rules` note.

use vellum_card::{Filter, Players, Words};

use super::HistoryFilters;
use crate::bitboard::Bitboard;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::memos::Met;
use crate::state::State;
use crate::table::GameTable;

impl HistoryFilters {
    /// Has the game ask `met`, once however many cards do.
    pub(crate) fn ask(&mut self, met: Met) {
        if !self.met.contains(&met) {
            self.met.push(met);
        }
    }

    /// Has the game count the permanents that `met` is true of, each once.
    pub(crate) fn count_once(&mut self, met: Met) {
        self.ask(met);
        if !self.met_counts.contains(&met) {
            self.met_counts.push(met);
        }
    }
}

impl<L: Layout> State<L> {
    /// Counts the permanent in `slot`, which deals `player` combat damage, among the sources that
    /// did this turn, for each filter that counts them and accepts it, read for its controller
    /// ([`Met::DealtCombatDamage`]), and among its controller's creatures that dealt any player
    /// combat damage ([`Met::DealtCombatDamageToPlayer`]). Each token of a stack is a source of its own (see CR 120.1:
    /// "An object that deals damage is the source of that damage.").
    #[cold]
    #[inline(never)]
    pub(super) fn count_damager(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let controller = self.controller(slot);
        for &(met, place) in t.tallies().met_counts() {
            match met {
                Met::DealtCombatDamage(filter)
                    if filter.matches(self, t, slot, controller, &Words::NONE) =>
                {
                    self.count_once(t, slot, (met, place), player)?;
                }
                // Counted for the creature's controller, whichever player it damaged.
                Met::DealtCombatDamageToPlayer => {
                    self.count_once(t, slot, (met, place), controller)?;
                }
                Met::DealtCombatDamage(_)
                | Met::DamagedBy(_)
                | Met::Blocked(_)
                | Met::Attacked(_)
                | Met::EnteredUnder
                | Met::AttackedPlayer
                | Met::PutCounterOn
                | Met::PutPlusOneCounterOn
                | Met::BecameTapped
                | Met::Fought
                | Met::ReceivedExcess
                | Met::SpellDamage(_)
                | Met::DamageFrom(_)
                | Met::CastAs(_) => {}
            }
        }
        Ok(())
    }

    /// Counts each of `attackers`, the creatures `player` declared, among those they attacked with
    /// this turn, for each filter that counts them and accepts it ([`Met::Attacked`]). The caller
    /// has the layers up to date with them as attacking creatures (see CR 508.1k), and every one
    /// is read before any is counted, so that a static ability that the count turns on changes
    /// none of them first.
    ///
    /// # Errors
    ///
    /// [`Full`] if a count or the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_attackers_matching(
        &mut self,
        t: &GameTable,
        player: Seat,
        attackers: Bitboard<L::Slot>,
    ) -> Result<(), Full> {
        let mut accepted = Vec::new();
        for &slot in self.battlefield() {
            if !attackers.contains(slot) {
                continue;
            }
            for &(met, place) in t.tallies().met_counts() {
                if let Met::Attacked(filter) = met
                    && filter.matches(self, t, slot, player, &Words::NONE)
                {
                    accepted.push((slot, (met, place)));
                }
            }
        }
        for (slot, counted) in accepted {
            self.count_once(t, slot, counted, player)?;
        }
        Ok(())
    }

    /// Counts the permanent in `slot`, or each token of a stack, at the place of `met` for
    /// `player`, unless it was counted there this turn: one with double strike, or one that attacks
    /// again, is counted once.
    fn count_once(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        (met, place): (Met, u8),
        player: Seat,
    ) -> Result<(), Full> {
        if self.has_met(t, slot, met, player) {
            return Ok(());
        }
        self.note_met_by(t, slot, met, player)?;
        let tokens = L::Count::try_from_u64(self.multiplicity(slot).max(1));
        self.count_at(t, place, player, tokens.ok_or(Full::here())?)
    }

    /// The count of `met` for `player` this turn. Zero, in a game no card of which asks.
    fn counted_once(&self, t: &GameTable, met: Met, player: Seat) -> L::Count {
        (t.tallies().met_counts().iter())
            .find(|&&(counted, _)| counted == met)
            .and_then(|&(_, place)| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// How many creatures dealt a player combat damage this turn while `player` controlled them,
    /// each once ([`vellum_card::Tally::CombatSourcesToPlayers`]).
    pub fn combat_sources_to_players(&self, t: &GameTable, player: Seat) -> L::Count {
        self.counted_once(t, Met::DealtCombatDamageToPlayer, player)
    }

    /// How many sources that `sources` accepted as they dealt the damage dealt `player` combat
    /// damage this turn, each once however often it did ([`State::note_damager_kinds`]).
    pub fn combat_damagers(
        &self,
        t: &GameTable,
        sources: &'static Filter,
        player: Seat,
    ) -> L::Count {
        self.counted_once(t, Met::DealtCombatDamage(sources), player)
    }

    /// Whether `player` attacked this turn with `least` or more different creatures that `filter`
    /// accepted as they became attacking creatures ([`State::note_attackers_matching`]).
    pub fn attacked_with_at_least(
        &self,
        t: &GameTable,
        filter: &'static Filter,
        least: u8,
        player: Seat,
    ) -> bool {
        let attacked = self.counted_once(t, Met::Attacked(filter), player);
        attacked.to_i64() >= i64::from(least)
    }

    /// Whether any of `players` attacked with that many ([`State::attacked_with_at_least`]), for a
    /// static ability of a permanent `you` control as its layer applies.
    pub fn attacked_with_at_least_for(
        &self,
        t: &GameTable,
        you: Seat,
        players: Players,
        filter: &'static Filter,
        least: u8,
    ) -> bool {
        let named = self.tally_players(you, players);
        (self.with_departed_actors(players, named).in_seat_order())
            .any(|player| self.attacked_with_at_least(t, filter, least, player))
    }
}
