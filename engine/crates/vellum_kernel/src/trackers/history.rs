//! Which kinds of thing happened this turn: one bit for each filter a card of the game asks
//! about, set as the thing happens, so that the answer survives the object leaving.
//!
//! Implements: none. Notes and reads the kinds of thing that card conditions ask about.

use vellum_card::{Colors, Filter, Span, Types, Words};

use super::Count;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _, Table as _};
use crate::memos::Memo;
use crate::player_set::PlayerSet;
use crate::state::State;
use crate::table::GameTable;

/// The card types a spell can have, by their bits in [`Count::SpellTypesCast`]. A land is never a
/// spell (see [CR 305.9]): "If an object is both a land and another card type, it can be played only
/// as a land. It can't be cast as a spell." Conspiracies and dungeons aren't cast either.
///
/// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
const SPELL_TYPES: [Types; 8] = [
    Types::ARTIFACT,
    Types::BATTLE,
    Types::CREATURE,
    Types::ENCHANTMENT,
    Types::KINDRED,
    Types::PLANESWALKER,
    Types::INSTANT,
    Types::SORCERY,
];

/// The card types a permanent can have, by their bits in [`Count::SacrificedTypes`]: the six
/// permanent types (see CR 110.4) and kindred.
const PERMANENT_TYPES: [Types; 7] = [
    Types::ARTIFACT,
    Types::BATTLE,
    Types::CREATURE,
    Types::ENCHANTMENT,
    Types::KINDRED,
    Types::PLANESWALKER,
    Types::LAND,
];

/// How many kinds a count of kinds has a bit for.
pub(crate) const MOST_KINDS: usize = 63;

/// The bit of the kind with this number in a count of kinds, such as
/// [`Count::SpellKindsCast`], for the numbers a count can hold: 0 to 62.
fn kind_bit(number: usize) -> Option<i64> {
    (number < MOST_KINDS).then(|| 1 << number)
}

/// One bit for each of `types` that is in `order`, by its place there. [`Full`] if a bit is past
/// those of [`Layout::Count`]: none of [`SPELL_TYPES`] or [`PERMANENT_TYPES`] is, since the byte of
/// [`crate::layout::Small`] has room for eight.
fn type_bits<L: Layout>(types: Types, order: &[Types]) -> Result<L::Count, Full> {
    let mut kinds = 0;
    for (number, &one) in order.iter().enumerate() {
        if types.intersects(one) {
            kinds |= kind_bit(number).ok_or(Full::here())?;
        }
    }
    L::Count::try_from_i64(kinds).ok_or(Full::here())
}

/// The bit of `filter` among `filters`, or none when no card of the game asks about it.
fn bit_of(filters: &[&Filter], filter: &Filter) -> i64 {
    (filters.iter())
        .position(|&asked| asked == filter)
        .and_then(kind_bit)
        .unwrap_or(0)
}

impl<L: Layout> State<L> {
    /// Notes which of the kinds of spell a card of the game asks about
    /// ([`super::Tallies::cast_filters`]) the spell in `slot` is, as `player` casts it, and
    /// returns the kinds it is the first of this turn and the kinds it is the second of. The
    /// second are kept only in a game with [`super::Tallies::ranks_casts`]. In a game whose
    /// cards ask about none it writes nothing, at the cost of one load of the table.
    ///
    /// # Errors
    ///
    /// [`Full`] if a kind's number is past the bits of [`Layout::Count`].
    #[inline]
    pub fn note_spell_kinds(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(L::Count, L::Count), Full> {
        let filters = t.tallies().cast_filters();
        if filters.is_empty() {
            return Ok((L::Count::ZERO, L::Count::ZERO));
        }
        let kinds = self.kinds_accepting(t, filters, player, slot)?;
        let again = t
            .tallies()
            .ranks_casts()
            .then_some(Count::SpellKindsCastAgain);
        self.note_kinds(t, Count::SpellKindsCast, again, player, kinds, false)
    }

    /// Notes which of the kinds of attacker a card of the game asks about
    /// ([`super::Tallies::attack_filters`]) the creature in `slot` is, as `player` declares it
    /// (see CR 508.1k). In a game whose cards ask about none it writes nothing, at the cost of
    /// one load of the table.
    ///
    /// # Errors
    ///
    /// [`Full`] if a kind's number is past the bits of [`Layout::Count`].
    #[inline]
    pub fn note_attacker_kinds(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let filters = t.tallies().attack_filters();
        if filters.is_empty() {
            return Ok(());
        }
        let kinds = self.kinds_accepting(t, filters, player, slot)?;
        self.note_kinds(t, Count::AttackerKinds, None, player, kinds, false)?;
        let this_combat = Count::AttackerKindsThisCombat;
        self.note_kinds(t, this_combat, None, player, kinds, false)?;
        Ok(())
    }

    /// Notes that `player` attacked each of `attacked` by declaring attackers, in `count`:
    /// [`Count::AttackedPlayers`], where an attack on a planeswalker is one on its controller,
    /// [`Count::AttackedPlayersThemselves`] or [`Count::AttackedPlayersThisCombat`]. Nothing, in a game no card of which asks
    /// ([`GameTable::tally_place`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if a seat's number is past the bits of [`Layout::Count`].
    pub fn note_attacked_players(
        &mut self,
        t: &GameTable,
        count: Count,
        player: Seat,
        attacked: PlayerSet,
    ) -> Result<(), Full> {
        let mut seats = 0;
        for seat in attacked.in_seat_order() {
            seats |= kind_bit(seat.index()).ok_or(Full::here())?;
        }
        let seats = L::Count::try_from_i64(seats).ok_or(Full::here())?;
        self.note_kinds(t, count, None, player, seats, false)?;
        Ok(())
    }

    /// Adds `types`, the card types of a spell `player` has just cast, to those they cast this turn
    /// ([`Count::SpellTypesCast`]). Nothing, in a game no card of which asks
    /// ([`GameTable::tally_place`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the bit of a type is past those of [`Layout::Count`]. None is: the eight types a
    /// spell can have fill the byte of [`crate::layout::Small`].
    pub fn note_spell_types(
        &mut self,
        t: &GameTable,
        player: Seat,
        types: Types,
    ) -> Result<(), Full> {
        let kinds = type_bits::<L>(types, &SPELL_TYPES)?;
        self.note_kinds(t, Count::SpellTypesCast, None, player, kinds, false)?;
        Ok(())
    }

    /// Adds `types`, the card types of permanents `player` sacrifices, to those of the permanents
    /// they sacrificed this turn ([`Count::SacrificedTypes`]). Nothing, in a game no card of which
    /// asks ([`GameTable::tally_place`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the count has no room.
    pub fn note_sacrificed_types(
        &mut self,
        t: &GameTable,
        player: Seat,
        types: Types,
    ) -> Result<(), Full> {
        let kinds = type_bits::<L>(types, &PERMANENT_TYPES)?;
        self.note_kinds(t, Count::SacrificedTypes, None, player, kinds, false)?;
        Ok(())
    }

    /// Notes `colors` as those of the spell most recently cast this turn, which `player` has just
    /// cast ([`Count::LastSpellColors`]), in place of the one before. Nothing, in a game no card of
    /// which asks ([`GameTable::tally_place`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the count's place is past those the layout keeps.
    pub fn note_last_spell_colors(
        &mut self,
        t: &GameTable,
        player: Seat,
        colors: Colors,
    ) -> Result<(), Full> {
        let Some(place) = t.tally_place(Count::LastSpellColors, Span::ThisTurn) else {
            return Ok(());
        };
        for (seat, row) in self.trackers.counts.as_mut_slice().iter_mut().enumerate() {
            let kept = (row.as_mut().get_mut(usize::from(place))).ok_or(Full::here())?;
            *kept = if seat == player.index() {
                L::Count::from(colors.0)
            } else {
                L::Count::ZERO
            };
        }
        Ok(())
    }

    /// The opponents of `you` who attacked them or a planeswalker they controlled this turn
    /// ([`State::note_attacked_players`]). Nobody, in a game no card of which asks.
    pub fn attackers_of(&self, t: &GameTable, you: Seat) -> PlayerSet {
        let bit = kind_bit(you.index()).unwrap_or(0);
        self.opponents_of(you).filter(|player| {
            let attacked = self.counted(t, Count::AttackedPlayers, Span::ThisTurn, player);
            attacked.to_i64() & bit != 0
        })
    }

    /// The opponents of `you` who did `deed` this turn: cast a spell (`Count::SpellsCast`,
    /// see CR 601.2) or declared at least one creature as an attacker (`Count::CreaturesAttacked`,
    /// see CR 508.4). Nobody, in a game no card of which asks.
    pub fn opponents_who(
        &self,
        t: &GameTable,
        you: Seat,
        deed: vellum_card::TurnDeed,
    ) -> PlayerSet {
        let count = match deed {
            vellum_card::TurnDeed::CastASpell => Count::SpellsCast,
            vellum_card::TurnDeed::AttackedWithACreature => Count::CreaturesAttacked,
        };
        self.opponents_of(you)
            .filter(|player| !self.counted(t, count, Span::ThisTurn, player).is_zero())
    }

    /// Whether `player` attacked `defender` themselves this turn, and not only a planeswalker of
    /// theirs ([`State::note_attacked_players`]). False, in a game no card of which asks.
    pub fn attacked_player(&self, t: &GameTable, player: Seat, defender: Seat) -> bool {
        self.attacked_player_in(t, Count::AttackedPlayersThemselves, player, defender)
    }

    /// [`State::attacked_player`] of the time that `count` keeps: this turn
    /// ([`Count::AttackedPlayersThemselves`]), this combat ([`Count::AttackedPlayersThisCombat`]) or
    /// the attacker's own last turn ([`Count::AttackedPlayersOwnTurn`]).
    pub fn attacked_player_in(
        &self,
        t: &GameTable,
        count: Count,
        player: Seat,
        defender: Seat,
    ) -> bool {
        let bit = kind_bit(defender.index()).unwrap_or(0);
        self.counted(t, count, Span::ThisTurn, player).to_i64() & bit != 0
    }

    /// Notes which of the kinds of source a card of the game asks about
    /// ([`super::Tallies::damager_filters`]) the permanent in `slot` is, as it deals `player`
    /// combat damage: for `player`, and for the permanent's controller, as whom the filters are
    /// read. Each is kept only in a game with a card that asks about that player. Counts the
    /// permanent too for each filter that counts the sources of such damage
    /// ([`State::combat_damagers`]). [`Full`] as [`State::note_attacker_kinds`] is.
    pub fn note_damager_kinds(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        if !t.tallies().met_counts().is_empty() {
            self.count_damager(t, player, slot)?;
        }
        let filters = t.tallies().damager_filters();
        if filters.is_empty() {
            return Ok(());
        }
        let controller = self.controller(slot);
        let mut kinds = self.kinds_accepting(t, filters, controller, slot)?;
        if t.tallies().notes_unnamed_damager() {
            kinds = self.with_unnamed_type(t, slot, filters.len(), kinds)?;
        }
        self.note_kinds(t, Count::CombatDamagerKinds, None, player, kinds, false)?;
        self.note_kinds(
            t,
            Count::CombatDamageDealtKinds,
            None,
            controller,
            kinds,
            false,
        )?;
        Ok(())
    }

    /// The kinds of entry a card of the game asks about ([`super::Tallies::entry_filters`])
    /// that the permanent in `slot`, which entered under `player`'s control, is. It writes
    /// nothing, so that every permanent of a batch is read before a count of any is written
    /// ([`State::note_entry_kinds`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if a kind's number is past the bits of [`Layout::Count`].
    pub fn entry_kinds_of(
        &self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<L::Count, Full> {
        self.kinds_accepting(t, t.tallies().entry_filters(), player, slot)
    }

    /// Notes that a permanent of the kinds `kinds` ([`State::entry_kinds_of`]) entered under
    /// `player`'s control, or several identical tokens with `stacked`, and returns the kinds
    /// that had not entered before this turn and those that now entered a second time. The
    /// second are kept only in a game with [`super::Tallies::ranks_entries`].
    ///
    /// # Errors
    ///
    /// [`Full`] if a count has no room.
    pub fn note_entry_kinds(
        &mut self,
        t: &GameTable,
        player: Seat,
        kinds: L::Count,
        stacked: bool,
    ) -> Result<(L::Count, L::Count), Full> {
        let again = t
            .tallies()
            .ranks_entries()
            .then_some(Count::EnteredKindsAgain);
        self.note_kinds(t, Count::EnteredKinds, again, player, kinds, stacked)
    }

    /// The kinds of sacrifice a card of the game asks about
    /// ([`super::Tallies::sacrifice_filters`]) that the permanent in `slot`, which `player`
    /// sacrifices, is, read while it is still on the battlefield.
    ///
    /// # Errors
    ///
    /// [`Full`] if a kind's number is past the bits of [`Layout::Count`].
    pub fn sacrificed_kinds_of(
        &self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<L::Count, Full> {
        self.kinds_accepting(t, t.tallies().sacrifice_filters(), player, slot)
    }

    /// Notes that `player` sacrificed a permanent of the kinds `kinds`
    /// ([`State::sacrificed_kinds_of`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the count has no room.
    pub fn note_sacrificed_kinds(
        &mut self,
        t: &GameTable,
        player: Seat,
        kinds: L::Count,
    ) -> Result<(), Full> {
        self.note_kinds(t, Count::SacrificedKinds, None, player, kinds, false)?;
        Ok(())
    }

    /// The kinds of crewer a card of the game asks about ([`super::Tallies::crewer_filters`])
    /// that the creature in `slot` is, as `player` taps it to pay for a crew ability.
    ///
    /// # Errors
    ///
    /// [`Full`] if a kind's number is past the bits of [`Layout::Count`].
    pub fn crewer_kinds_of(
        &self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<L::Count, Full> {
        self.kinds_accepting(t, t.tallies().crewer_filters(), player, slot)
    }

    /// The bits of the filters of `filters` that accept the object in `slot`, for `player`.
    #[cold]
    #[inline(never)]
    pub(crate) fn kinds_accepting(
        &self,
        t: &GameTable,
        filters: &[&Filter],
        player: Seat,
        slot: L::Slot,
    ) -> Result<L::Count, Full> {
        let mut kinds = 0;
        for (number, filter) in filters.iter().enumerate() {
            if filter.matches(self, t, slot, player, &Words::NONE) {
                kinds |= kind_bit(number).ok_or(Full::here())?;
            }
        }
        L::Count::try_from_i64(kinds).ok_or(Full::here())
    }

    /// Adds `kinds` to `player`'s `count`, a set of bits, and with `again` adds to it the
    /// kinds that `count` had already, or every kind of `kinds` for several objects at once
    /// (`stacked`). Returns the bits newly set in each.
    #[cold]
    #[inline(never)]
    pub(super) fn note_kinds(
        &mut self,
        t: &GameTable,
        count: Count,
        again: Option<Count>,
        player: Seat,
        kinds: L::Count,
        stacked: bool,
    ) -> Result<(L::Count, L::Count), Full> {
        let kinds = kinds.to_i64();
        let before = self.counted(t, count, Span::ThisTurn, player).to_i64();
        let first = self.add_kinds(t, count, player, kinds & !before)?;
        let second = match again {
            Some(again) => {
                let repeated = if stacked { kinds } else { kinds & before };
                let noted = self.counted(t, again, Span::ThisTurn, player).to_i64();
                self.add_kinds(t, again, player, repeated & !noted)?
            }
            None => L::Count::ZERO,
        };
        Ok((first, second))
    }

    /// Adds the bits `new`, none of them set, to `player`'s `count`, so none carries into
    /// another.
    fn add_kinds(
        &mut self,
        t: &GameTable,
        count: Count,
        player: Seat,
        new: i64,
    ) -> Result<L::Count, Full> {
        let new = L::Count::try_from_i64(new).ok_or(Full::here())?;
        if new > L::Count::ZERO {
            self.count_by(t, count, player, new)?;
        }
        Ok(new)
    }

    /// Whether `player` cast a spell this turn that `filter` accepted as it became cast, for a
    /// filter some card of the game asks about ([`super::Tallies::cast_filters`]).
    pub fn cast_spell_kind(&self, t: &GameTable, filter: &Filter, player: Seat) -> bool {
        let filters = t.tallies().cast_filters();
        self.noted_kind(t, Count::SpellKindsCast, filters, filter, player)
    }

    /// Whether `player` declared an attacker this turn that `filter` accepted as it was
    /// declared, for a filter some card of the game asks about
    /// ([`super::Tallies::attack_filters`]).
    pub fn attacked_with_kind(&self, t: &GameTable, filter: &Filter, player: Seat) -> bool {
        let filters = t.tallies().attack_filters();
        self.noted_kind(t, Count::AttackerKinds, filters, filter, player)
    }

    /// Whether a source that `filter` accepted as it dealt the damage dealt `player` combat
    /// damage this turn, for a filter some card of the game asks about
    /// ([`super::Tallies::damager_filters`]).
    pub fn dealt_combat_damage_by_kind(
        &self,
        t: &GameTable,
        filter: &Filter,
        player: Seat,
    ) -> bool {
        let filters = t.tallies().damager_filters();
        self.noted_kind(t, Count::CombatDamagerKinds, filters, filter, player)
    }

    /// Whether `player` dealt a player combat damage this turn with a source they controlled that
    /// `filter` accepted as it dealt the damage, for a filter some card of the game asks about
    /// ([`super::Tallies::damager_filters`]).
    pub fn dealt_combat_damage_with_kind(
        &self,
        t: &GameTable,
        filter: &Filter,
        player: Seat,
    ) -> bool {
        let filters = t.tallies().damager_filters();
        self.noted_kind(t, Count::CombatDamageDealtKinds, filters, filter, player)
    }

    /// `kinds` with the bit of the kind numbered `number` too, if the permanent in `slot` has a
    /// creature type that no card of the game names, as one that is every creature type does (see
    /// CR 702.73a).
    #[cold]
    #[inline(never)]
    fn with_unnamed_type(
        &self,
        t: &GameTable,
        slot: L::Slot,
        number: usize,
        kinds: L::Count,
    ) -> Result<L::Count, Full> {
        let types = crate::filter::creature_types(self, t, slot);
        if !types.unnamed_creature_type() && !types.every_creature_type() {
            return Ok(kinds);
        }
        let bit = kind_bit(number).ok_or(Full::here())?;
        L::Count::try_from_i64(kinds.to_i64() | bit).ok_or(Full::here())
    }

    /// Whether `player` dealt a player combat damage this turn with a source they controlled that
    /// had, as it dealt the damage, a creature type that no card of the game names, in a game
    /// where a spell may have one ([`super::Tallies::notes_unnamed_damager`]).
    ///
    /// The game does not keep which type it was. The spell and the source have such a type only
    /// from that player's choices, who would choose the same type for both, so one is taken for
    /// the other.
    pub fn dealt_combat_damage_with_unnamed_type(&self, t: &GameTable, player: Seat) -> bool {
        let tallies = t.tallies();
        tallies.notes_unnamed_damager()
            && kind_bit(tallies.damager_filters().len()).is_some_and(|bit| {
                let kinds = Count::CombatDamageDealtKinds;
                self.counted(t, kinds, Span::ThisTurn, player).to_i64() & bit != 0
            })
    }

    /// Whether a permanent that `filter` accepted entered under `player`'s control in the turn
    /// `span` names, this one or the last, and whether a second one did, for a filter some card of
    /// the game asks about ([`super::Tallies::entry_filters`]).
    pub fn entry_kind(
        &self,
        t: &GameTable,
        span: Span,
        filter: &Filter,
        player: Seat,
    ) -> (bool, bool) {
        let bit = bit_of(t.tallies().entry_filters(), filter);
        let noted = |count| self.counted(t, count, span, player).to_i64() & bit != 0;
        (noted(Count::EnteredKinds), noted(Count::EnteredKindsAgain))
    }

    /// Whether `player` sacrificed a permanent this turn that `filter` accepted, for a filter
    /// some card of the game asks about ([`super::Tallies::sacrifice_filters`]).
    pub fn sacrificed_kind(&self, t: &GameTable, filter: &Filter, player: Seat) -> bool {
        let filters = t.tallies().sacrifice_filters();
        self.noted_kind(t, Count::SacrificedKinds, filters, filter, player)
    }

    /// Whether the permanent in `slot` entered under `player`'s control in the turn `span` names as
    /// the first permanent that `filter` accepted ([`Memo::FirstEntry`],
    /// [`Memo::FirstEntryLastTurn`]).
    pub fn first_to_enter(
        &self,
        t: &GameTable,
        slot: L::Slot,
        span: Span,
        player: Seat,
        filter: &Filter,
    ) -> bool {
        let bit = bit_of(t.tallies().entry_filters(), filter);
        self.memos(slot).iter().any(|memo| {
            let (entered, under, kinds) = if let Memo::FirstEntry(under, kinds) = memo {
                (Span::ThisTurn, under, kinds)
            } else if let Memo::FirstEntryLastTurn(under, kinds) = memo {
                (Span::LastTurn, under, kinds)
            } else {
                return false;
            };
            entered == span && under == player && kinds.to_i64() & bit != 0
        })
    }

    /// Keeps what each permanent was the first to enter as this turn as that of last turn, and
    /// forgets last turn's, as the next turn begins. Only in a game with
    /// [`super::Tallies::ranks_last_entries`].
    #[cold]
    #[inline(never)]
    pub(crate) fn age_first_entries(&mut self) {
        let done = (self.memos).end(|e| !matches!(e.memo, Memo::FirstEntryLastTurn(..)));
        self.settle_ended(done);
        for e in self.memos.entries.as_mut_slice() {
            if let Memo::FirstEntry(under, kinds) = e.memo {
                e.memo = Memo::FirstEntryLastTurn(under, kinds);
            }
        }
    }

    /// Whether the spell in `slot` was the first, and whether it was the second, spell that
    /// `filter` accepted that its caster cast this turn ([`Memo::CastRank`]).
    pub fn cast_rank(&self, t: &GameTable, slot: L::Slot, filter: &Filter) -> (bool, bool) {
        let bit = bit_of(t.tallies().cast_filters(), filter);
        self.cast_rank_memo(slot)
            .map_or((false, false), |(first, second)| {
                (first.to_i64() & bit != 0, second.to_i64() & bit != 0)
            })
    }

    /// The [`Memo::CastRank`] of the spell in `slot`.
    fn cast_rank_memo(&self, slot: L::Slot) -> Option<(L::Count, L::Count)> {
        self.memos(slot).iter().find_map(|memo| {
            if let Memo::CastRank(first, second) = memo {
                Some((first, second))
            } else {
                None
            }
        })
    }

    /// The kinds of which the spell in `slot` was the first its caster cast this turn
    /// ([`Memo::CastRank`]), if it was the first of any.
    pub fn first_cast_kinds(&self, slot: L::Slot) -> Option<L::Count> {
        self.cast_rank_memo(slot)
            .and_then(|(first, _)| (first > L::Count::ZERO).then_some(first))
    }

    /// Whether the permanent in `slot` was a spell `player` cast this turn that was the first
    /// that `filter` accepted ([`Memo::CastThisTurn`]).
    pub fn first_cast_was(
        &self,
        t: &GameTable,
        slot: L::Slot,
        player: Seat,
        filter: &Filter,
    ) -> bool {
        let bit = bit_of(t.tallies().cast_filters(), filter);
        self.memos(slot).iter().any(|memo| {
            matches!(memo, Memo::CastThisTurn(caster, kinds)
                if caster == player && kinds.to_i64() & bit != 0)
        })
    }

    /// Whether the permanent in `slot` was a spell `player` cast this turn
    /// ([`Memo::CastThisTurn`]).
    pub fn cast_this_turn_by(&self, slot: L::Slot, player: Seat) -> bool {
        self.memos(slot)
            .iter()
            .any(|memo| matches!(memo, Memo::CastThisTurn(caster, _) if caster == player))
    }

    /// Whether `kinds`, what a Vehicle remembers of its crewers ([`Memo::CrewedByKinds`]), says
    /// that `filter` accepted one of them.
    pub fn crewed_by_kind(t: &GameTable, filter: &Filter, kinds: L::Count) -> bool {
        kinds.to_i64() & bit_of(t.tallies().crewer_filters(), filter) != 0
    }

    /// Whether `player`'s `count`, a set of one bit for each of `filters`, has `filter`'s.
    pub(super) fn noted_kind(
        &self,
        t: &GameTable,
        count: Count,
        filters: &[&Filter],
        filter: &Filter,
        player: Seat,
    ) -> bool {
        let noted = self.counted(t, count, Span::ThisTurn, player).to_i64();
        noted & bit_of(filters, filter) != 0
    }
}
