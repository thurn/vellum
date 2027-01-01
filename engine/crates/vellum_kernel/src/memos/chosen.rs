//! Values chosen as permanents enter (see CR 614.12a).
//!
//! Implements: none. Reads the values from the memo store.

use super::{Kinds, Layout, Memo, Remembered, State};
use crate::chosen::{CARD_TYPES, ChosenValue};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::object::ObjectRef;
use crate::player_set::PlayerSet;
use crate::table::{Capability, GameTable};
use vellum_card::{ChosenKind, Colors, Filter, Types};

impl<L: Layout> State<L> {
    /// The value the permanent in `slot` chose as it entered
    /// (see [CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a)), if it chose one,
    /// or the first of several. A reader that wants a value of one kind names it
    /// ([`State::chosen_of`]). With no permanent in the game that chose one, one AND.
    #[inline]
    pub fn chosen(&self, slot: L::Slot) -> Option<ChosenValue<L>> {
        self.all_chosen(slot).next()
    }

    /// The value of `kind` ([`ChosenValue::kind`]) that the permanent in `slot` chose as it
    /// entered, if it chose one. A permanent may choose several of different kinds, as "choose an
    /// opponent and a card name" says, and keeps a memo for each. Of two card names, which two
    /// players chose, it is the first: [`State::chosen_names`] has both.
    #[inline]
    pub fn chosen_of(&self, slot: L::Slot, kind: ChosenKind) -> Option<ChosenValue<L>> {
        self.all_chosen(slot).find(|value| value.kind() == kind)
    }

    /// Has the permanent in `slot` keep `value`, which an ability chose as it resolved, for its
    /// linked abilities to read. A card name is kept beside the names chosen before it, since an
    /// ability that triggered twice made both choices, and its linked ability refers to each (see
    /// CR 607.2d: "The second ability refers only to a choice made as a result of the first
    /// ability."). A value of another kind replaces the earlier one of its kind. The layers may
    /// affect different objects now, so their results are stale.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn link_chosen(&mut self, slot: L::Slot, value: ChosenValue<L>) -> Result<(), Full> {
        if value.kind() == ChosenKind::CardName {
            if self.all_chosen(slot).any(|old| old == value) {
                return Ok(());
            }
            self.remember(slot, Memo::Chosen(value))?;
            self.flags.derived_dirty = true;
            return Ok(());
        }
        self.keep_last_chosen(slot, value)
    }

    /// Has the permanent in `slot` keep `value` in place of the one of its kind it chose before, a
    /// card name too: "the last chosen name". The layers read it, so their results are stale.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn keep_last_chosen(&mut self, slot: L::Slot, value: ChosenValue<L>) -> Result<(), Full> {
        self.end_chosen(slot, &|old| old.kind() == value.kind());
        self.remember(slot, Memo::Chosen(value))?;
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// Shelves the values the permanent in `slot` chose, as it is about to become a copy of
    /// `becoming`: the abilities of another card are not linked to those choices (see CR 607.2d).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub(crate) fn shelve_choices(&mut self, slot: L::Slot, becoming: L::Card) -> Result<(), Full> {
        let card = self.object(slot).card;
        if card == becoming || self.chosen(slot).is_none() {
            return Ok(());
        }
        self.flags.derived_dirty = true;
        self.remember(slot, Memo::ShelvedUnder(card))
    }

    /// Returns the choices shelved for the abilities the permanent in `slot` has again, as a
    /// copy effect on it ends. Those made or shelved since were for abilities it has lost.
    pub(crate) fn unshelve_choices(&mut self, slot: L::Slot) {
        let card = self.object(slot).card;
        let marks = |memo: Memo<L>| matches!(memo, Memo::ShelvedUnder(under) if under == card);
        if !self.memos(slot).iter().any(marks) {
            return;
        }
        // Entries are visited in the order they were written.
        let passed = core::cell::Cell::new(false);
        let done = self.memos.end(|e| {
            if e.slot != slot {
                return true;
            }
            if marks(e.memo) {
                passed.set(true);
                return false;
            }
            !(passed.get() && matches!(e.memo, Memo::Chosen(_) | Memo::ShelvedUnder(_)))
        });
        self.settle_ended(done);
        self.flags.derived_dirty = true;
    }

    /// Where among `entries` the values the abilities of the permanent in `slot` read begin:
    /// after the last it shelved.
    fn shelved_end(entries: &[Remembered<L>], slot: L::Slot) -> usize {
        let marker =
            |e: &Remembered<L>| e.slot == slot && matches!(e.memo, Memo::ShelvedUnder(_));
        entries.iter().rposition(marker).map_or(0, |at| at + 1)
    }

    /// Ends the values not shelved that the permanent in `slot` chose and `ends` accepts.
    fn end_chosen(&mut self, slot: L::Slot, ends: &dyn Fn(ChosenValue<L>) -> bool) {
        let marker =
            |e: &Remembered<L>| e.slot == slot && matches!(e.memo, Memo::ShelvedUnder(_));
        let markers = self.memos.of(Kinds::CHOSEN).iter().filter(|e| marker(e));
        let ahead = core::cell::Cell::new(markers.count());
        let done = self.memos.end(|e| {
            if marker(e) {
                ahead.set(ahead.get() - 1);
            }
            !(ahead.get() == 0
                && e.slot == slot
                && matches!(e.memo, Memo::Chosen(old) if ends(old)))
        });
        self.settle_ended(done);
    }

    /// The values the permanent in `slot` chose as it entered, in the order it chose them,
    /// less any it has shelved.
    pub fn all_chosen(&self, slot: L::Slot) -> impl Iterator<Item = ChosenValue<L>> {
        let all = self.memos.of(Kinds::CHOSEN);
        (all[Self::shelved_end(all, slot)..].iter()).filter_map(move |entry| {
            if let Memo::Chosen(value) = entry.memo
                && entry.slot == slot
            {
                Some(value)
            } else {
                None
            }
        })
    }

    /// The card names the permanent in `slot` chose. A reader of "the chosen name" asks about
    /// each: an ability that triggered twice chose two (see
    /// [`State::link_chosen`]). The choice of a card outside this game has no name.
    pub fn card_names_chosen<'a>(
        &'a self,
        t: &'a GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = &'static str> + 'a {
        self.all_chosen(slot)
            .filter_map(move |value| value.card_name(t).filter(|name| !name.is_empty()))
    }

    /// Whether the object in `object` has a card name that the permanent in `chooser` chose.
    pub fn has_chosen_name(&self, t: &GameTable, chooser: L::Slot, object: L::Slot) -> bool {
        (self.card_names_chosen(t, chooser)).any(|name| self.has_name(t, object, name))
    }

    /// The value of `kind` that `object` chose as it entered, also once it has left the
    /// battlefield (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information." In a game with [`Capability::ReadsChosen`] a permanent that chose a value has
    /// a row whenever an ability of it was waiting or on the stack as it left.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub fn chosen_by(&self, object: ObjectRef<L>, kind: ChosenKind) -> Option<ChosenValue<L>> {
        if self.is_current(object) {
            self.chosen_of(object.slot, kind)
        } else {
            self.last_known(object)?.chosen_of(kind)
        }
    }

    /// Has the permanent in `slot` remember `value` as the one it chose, in place of any it
    /// remembered, as one that chooses each time it transforms into a face does (see CR 701.27i).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn choose_anew(&mut self, slot: L::Slot, value: ChosenValue<L>) -> Result<(), Full> {
        if self.chosen(slot).is_some() {
            self.end_chosen(slot, &|_| true);
        }
        self.remember(slot, Memo::Chosen(value))
    }

    /// The player the permanent in `slot` chose as it entered, as Stuffy Doll's "the chosen
    /// player" reads it, if it chose one and that player is still in the game (see
    /// [CR 800.4a]): "When a player leaves the game, all objects ... owned by that player leave
    /// the game ...". A chosen player who has left is nobody.
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    #[inline]
    pub fn chosen_player(&self, slot: L::Slot) -> Option<Seat> {
        self.still_playing(self.chosen_of(slot, ChosenKind::Player))
    }

    /// [`State::chosen_player`] of `object`, also once it has left the battlefield
    /// ([`State::chosen_by`]).
    pub fn player_chosen_by(&self, object: ObjectRef<L>) -> Option<Seat> {
        self.still_playing(self.chosen_by(object, ChosenKind::Player))
    }

    /// The players who chose the word at `place` in the list of words of the face the permanent in
    /// `slot` has now ([`vellum_card::Players::WhoChose`]), as it entered
    /// ([`ChosenKind::WordOfEach`]). Nobody for a permanent that entered without the choice, and for
    /// one that has become a copy of another card since, whose words are not those chosen (see
    /// [CR 607.2d]): "The second ability refers only to a choice made as a result of the first
    /// ability."
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    pub fn who_chose(&self, t: &GameTable, slot: L::Slot, place: u8) -> PlayerSet {
        let face = self.definition(slot).face(t);
        let Some(named) = t.anchors_of(face).nth(usize::from(place)) else {
            return PlayerSet::NOBODY;
        };
        self.all_chosen(slot)
            .find_map(|value| {
                if let ChosenValue::WordOf { word, players } = value
                    && word == named
                {
                    Some(players)
                } else {
                    None
                }
            })
            .unwrap_or(PlayerSet::NOBODY)
    }

    /// The two players `object` chose as it entered ([`ChosenKind::TwoPlayers`]), also once it has
    /// left the battlefield ([`State::chosen_by`]): those of them still in the game, as
    /// [`State::chosen_player`] reads one.
    #[cold]
    #[inline(never)]
    pub fn two_players_chosen_by(&self, object: ObjectRef<L>) -> crate::PlayerSet {
        self.chosen_by(object, ChosenKind::TwoPlayers)
            .and_then(ChosenValue::two_players)
            .map_or(crate::PlayerSet::NOBODY, |players| {
                players.filter(|player| self.players().contains(player))
            })
    }

    #[inline]
    pub(crate) fn still_playing(&self, chosen: Option<ChosenValue<L>>) -> Option<Seat> {
        let seat = chosen?.player()?;
        self.players().contains(seat).then_some(seat)
    }

    /// The permanents on the battlefield that chose a card name this game can match, with
    /// their chosen names. A phased-out permanent still remembers its choice, but it is
    /// "treated as though it's not on the battlefield" (see [CR 702.26d]).
    ///
    /// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
    #[inline]
    pub fn chosen_names(&self, t: &GameTable) -> impl Iterator<Item = (L::Slot, &'static str)> {
        let all = self.memos.of(Kinds::CHOSEN);
        all.iter().enumerate().filter_map(move |(at, entry)| {
            let Memo::Chosen(chosen) = entry.memo else {
                return None;
            };
            let name = chosen.card_name(t).filter(|name| !name.is_empty())?;
            if at < Self::shelved_end(all, entry.slot) {
                return None;
            }
            self.permanent_at(entry.slot).map(|_| (entry.slot, name))
        })
    }

    /// The permanents on the battlefield that chose a number as they entered, with their
    /// numbers. A phased-out one is left out, as in [`State::chosen_names`].
    pub fn chosen_numbers(&self) -> impl Iterator<Item = (L::Slot, u8)> {
        (self.memos.of(Kinds::CHOSEN).iter()).filter_map(move |entry| {
            let Memo::Chosen(ChosenValue::Number(number)) = entry.memo else {
                return None;
            };
            self.permanent_at(entry.slot).map(|_| (entry.slot, number))
        })
    }

    /// The permanents on the battlefield that chose a card type as they entered, with their card
    /// types. A phased-out one is left out, as in [`State::chosen_names`].
    pub fn chosen_card_types(&self) -> impl Iterator<Item = (L::Slot, Types)> {
        (self.memos.of(Kinds::CHOSEN).iter()).filter_map(move |entry| {
            let Memo::Chosen(ChosenValue::CardType(n)) = entry.memo else {
                return None;
            };
            self.permanent_at(entry.slot)
                .map(|_| (entry.slot, CARD_TYPES[usize::from(n)].0))
        })
    }

    /// The permanents on the battlefield that chose a color as they entered, with their
    /// chosen colors. A phased-out one is left out, as in [`State::chosen_names`].
    pub fn chosen_colors(&self) -> impl Iterator<Item = (L::Slot, Colors)> {
        (self.memos.of(Kinds::CHOSEN).iter()).filter_map(move |entry| {
            let Memo::Chosen(ChosenValue::Color(colors)) = entry.memo else {
                return None;
            };
            self.permanent_at(entry.slot).map(|_| (entry.slot, colors))
        })
    }

    /// The value of X with which `filter`, read for the permanent or source in `slot`, is
    /// evaluated: the value of the kind it reads that the permanent chose as it entered
    /// ([`ChosenValue::x`]), or the chosen player's seat for "the chosen player's", or zero, for
    /// which nothing passes. Zero with no card in the game reading one: one test of the table.
    #[inline]
    pub fn chosen_x(&self, t: &GameTable, slot: L::Slot, filter: &Filter) -> u32 {
        if !t.can(Capability::ReadsChosen) || !filter.reads_chosen() {
            return 0;
        }
        self.chosen_x_slow(self.chosen_of(slot, kind_read(filter)))
    }

    /// [`State::chosen_x`] for `source`, the source of an ability of the card `holder`, also once
    /// it has left the battlefield ([`State::chosen_by`]). An ability on the stack whose source has
    /// since become a copy reads what was shelved for its own card (see CR 607.2d).
    #[inline]
    pub fn chosen_x_by(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        holder: Option<L::Card>,
        filter: &Filter,
    ) -> u32 {
        if !t.can(Capability::ReadsChosen) || !filter.reads_chosen() {
            return 0;
        }
        let kind = kind_read(filter);
        let shelved = holder
            .filter(|_| self.is_current(source))
            .and_then(|card| self.shelved_for(source.slot, card, kind));
        self.chosen_x_slow(shelved.or_else(|| self.chosen_by(source, kind)))
    }

    /// The value of `kind` that the permanent in `slot` has shelved for the abilities of `card`.
    fn shelved_for(
        &self,
        slot: L::Slot,
        card: L::Card,
        kind: ChosenKind,
    ) -> Option<ChosenValue<L>> {
        let all = self.memos.of(Kinds::CHOSEN);
        let marker = |e: &Remembered<L>| {
            e.slot == slot && matches!(e.memo, Memo::ShelvedUnder(under) if under == card)
        };
        let end = all.iter().position(marker)?;
        let group = &all[Self::shelved_end(&all[..end], slot)..end];
        group.iter().find_map(|entry| {
            if let Memo::Chosen(value) = entry.memo
                && entry.slot == slot
                && value.kind() == kind
            {
                Some(value)
            } else {
                None
            }
        })
    }

    #[cold]
    #[inline(never)]
    fn chosen_x_slow(&self, chosen: Option<ChosenValue<L>>) -> u32 {
        let Some(value) = chosen else {
            return 0;
        };
        match value.player() {
            Some(seat) if !self.players().contains(seat) => 0,
            _ => value.x(),
        }
    }
}

/// The kind of chosen value that `filter`, which reads one, asks for, as
/// [`ChosenValue::kind`] names it. An opponent is remembered as the player it is, and a filter
/// that names no kind ([`vellum_card::Players::Chosen`]) reads a player.
fn kind_read(filter: &Filter) -> ChosenKind {
    match filter.chosen_kind() {
        Some(ChosenKind::Opponent) | None => ChosenKind::Player,
        Some(kind) => kind,
    }
}

/// The mana color chosen as the permanent in `source` entered ([`ChosenValue::Color`]), if it
/// chose one. Used by [`vellum_card::Kinds::Chosen`] (Heraldic Banner, Coldsteel Heart) and
/// mana-production triggers that add mana of the chosen color.
#[inline]
pub fn chosen_color<L: Layout>(s: &State<L>, source: L::Slot) -> Option<vellum_card::ManaColor> {
    let ChosenValue::Color(colors) = s.chosen_of(source, ChosenKind::Color)? else {
        return None;
    };
    (colors.0.is_power_of_two() && colors.0 < (1 << 5))
        .then(|| vellum_card::ManaColor::ALL[colors.0.trailing_zeros() as usize])
}
