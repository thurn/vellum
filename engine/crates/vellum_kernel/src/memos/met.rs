//! What kinds of object damaged a permanent this turn, or were in a declared block with it: "a
//! creature dealt damage this turn by a Spider you controlled", "a creature that blocked or was
//! blocked by a legendary creature this turn". And which player a permanent entered under the
//! control of: "each creature that entered the battlefield under your control this turn". And which
//! players put a counter on it: "each permanent you control that you've put a counter on this turn".
//!
//! Each kind a card of the game asks about is a [`Met`], numbered by its place in
//! [`crate::trackers::Tallies::met`]. What the other object is counts as the damage is dealt or
//! the blocks are declared, so its filter is read then, once for each player as "you", and the
//! permanent remembers the players whose filter accepted it ([`Memo::Met`]). The other object may
//! leave or change afterward, and so may the controller of a permanent that entered.
//!
//! Two questions are about the permanent itself: to which players it dealt combat damage as a source
//! that a filter accepted, and which players attacked with it as a creature that one accepted. They
//! keep a permanent from being counted twice ([`crate::trackers::Tallies::met_counts`]).
//!
//! Implements: none. Stores what the combat and damage rules of `vellum_rules` note.

#[cfg(doc)]
use vellum_card::Condition;
use vellum_card::{CounterKind, Filter};

use super::{Kinds, Memo};
use crate::PlayerSet;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::static_ability::Inputs;
use crate::table::GameTable;

/// One question a card of the game asks about the objects a permanent met this turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Met {
    /// A source this filter accepts dealt it damage
    /// ([`Filter::DealtDamageByMatchingThisTurn`]).
    DamagedBy(&'static Filter),
    /// It blocked, or was blocked by, a creature this filter accepts
    /// ([`Filter::BlockedOrBlockedByMatchingThisTurn`]).
    Blocked(&'static Filter),
    /// It dealt combat damage to the player as a source this filter accepts
    /// ([`Filter::ControlledByDealtCombatDamageBy`]). The players it is remembered for are those
    /// dealt the damage.
    DealtCombatDamage(&'static Filter),
    /// The player attacked with it as a creature this filter accepts
    /// ([`Condition::AttackedWithAtLeast`]).
    Attacked(&'static Filter),
    /// It entered the battlefield under the player's control ([`Filter::EnteredUnderYouThisTurn`]).
    EnteredUnder,
    /// It was declared as an attacker that attacks the player ([`Filter::AttackedYouThisTurn`]), and
    /// not a planeswalker or a battle.
    AttackedPlayer,
    /// The player put a counter on it, also as it entered ([`Filter::PutCounterOnThisTurn`]).
    PutCounterOn,
    /// The player put a +1/+1 counter on it, also as it entered
    /// ([`Filter::PutPlusOneCounterOnThisTurn`]).
    PutPlusOneCounterOn,
    /// It is a spell this filter accepts that dealt a player damage
    /// ([`vellum_card::PlayerDamage::spells`]). No permanent remembers this one: the player has an
    /// entry with its number ([`crate::effects::damage_sources::TurnFact::SpellDamage`]).
    SpellDamage(&'static Filter),
    /// It became tapped ([`Condition::FirstTimeTappedThisTurn`]), remembered for every player.
    BecameTapped,
    /// It fought ([`Condition::FoughtThisTurn`]), remembered for every player.
    Fought,
    /// It was dealt excess damage ([`Condition::ReceivedExcessThisTurn`]), remembered for every
    /// player.
    ReceivedExcess,
    /// It dealt combat damage to some player ([`vellum_card::Tally::CombatSourcesToPlayers`]). The
    /// players it is remembered for are those who controlled it then.
    DealtCombatDamageToPlayer,
    /// It is a source this filter accepts that dealt damage, whose amounts the game adds up
    /// ([`vellum_card::Tally::DamageTakenFrom`], [`vellum_card::Amount::DamageTakenThisTurnFrom`]).
    /// No permanent remembers this one: what was dealt the damage has an entry with its number
    /// ([`crate::effects::damage_sources::TurnFact::PlayerDamagedBy`],
    /// [`crate::effects::damage_sources::TurnFact::PermanentDamagedBy`]).
    DamageFrom(&'static Filter),
    /// It is a spell this filter accepted as it was cast
    /// ([`vellum_card::ChoiceEffect::DealHalfOfSpellsDamage`]). No permanent remembers this one: its
    /// caster has an entry with its number
    /// ([`crate::effects::damage_sources::TurnFact::CastMatching`]).
    CastAs(&'static Filter),
}

impl Met {
    /// Whether it is answered as counters are put on a permanent ([`State::note_counter_put`]).
    pub fn is_of_counters(self) -> bool {
        matches!(self, Met::PutCounterOn | Met::PutPlusOneCounterOn)
    }

    /// Adds the question `filter` itself asks, if it asks one, to `asked`, unless it is there.
    pub(crate) fn add_asked(filter: Filter, asked: &mut Vec<Met>) {
        // Answered from the source's identity instead ([`Memo::DamagedBy`]).
        if filter.is_dealt_damage_by_kept() || filter.is_dealt_damage_by_host() {
            return;
        }
        let met = if let Filter::DealtDamageByMatchingThisTurn(by) = filter {
            Met::DamagedBy(by)
        } else if let Filter::BlockedOrBlockedByMatchingThisTurn(by) = filter {
            Met::Blocked(by)
        } else if let Filter::ControlledByDealtCombatDamageBy { sources, .. } = filter {
            Met::DealtCombatDamage(sources)
        } else if filter == Filter::EnteredUnderYouThisTurn {
            Met::EnteredUnder
        } else if filter == Filter::AttackedYouThisTurn {
            Met::AttackedPlayer
        } else if filter == Filter::PutCounterOnThisTurn {
            Met::PutCounterOn
        } else if filter == Filter::PutPlusOneCounterOnThisTurn {
            Met::PutPlusOneCounterOn
        } else {
            return;
        };
        if !asked.contains(&met) {
            asked.push(met);
        }
    }
}

impl<L: Layout> State<L> {
    /// Has the permanent in `slot` remember each question of the game that `accepts` answers yes
    /// for some player as "you", about the object it just met or its own arrival.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_met(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        accepts: &dyn Fn(&State<L>, Met, Seat) -> bool,
    ) -> Result<(), Full> {
        for (number, &met) in t.tallies().met().iter().enumerate() {
            let players = (self.players()).filter(|player| accepts(self, met, player));
            if !players.is_empty() {
                let number = u8::try_from(number).map_err(|_| Full::here())?;
                self.remember_met(slot, players, number)?;
            }
        }
        Ok(())
    }

    /// Has the permanent in `slot` remember that `by` put counters of `kind` on it, in a game with a
    /// card that asks ([`Met::is_of_counters`]). A static ability that asks makes the layer results
    /// stale, so the caller derives them again.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_counter_put(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        kind: CounterKind,
        by: Seat,
    ) -> Result<(), Full> {
        self.note_met(t, slot, &|_, met, you| {
            you == by
                && (met == Met::PutCounterOn
                    || met == Met::PutPlusOneCounterOn && kind == CounterKind::PlusOne)
        })?;
        if self.layer_inputs.contains(Inputs::TURN) {
            self.flags.derived_dirty = true;
        }
        Ok(())
    }

    /// Whether `you` put a counter that `filter` asks about on the permanent in `slot` this turn:
    /// [`Filter::PutPlusOneCounterOnThisTurn`], or else [`Filter::PutCounterOnThisTurn`].
    pub fn was_given_counter(
        &self,
        t: &GameTable,
        slot: L::Slot,
        filter: Filter,
        you: Seat,
    ) -> bool {
        let met = if filter == Filter::PutPlusOneCounterOnThisTurn {
            Met::PutPlusOneCounterOn
        } else {
            Met::PutCounterOn
        };
        self.has_met(t, slot, met, you)
    }

    /// Has the permanent in `slot` remember that it became tapped this turn, in a game with a card that asks
    /// ([`Met::BecameTapped`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_tapped(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        self.note_met(t, slot, &|_, met, _| met == Met::BecameTapped)
    }

    /// Whether the permanent in `slot` became tapped this turn, before the event in progress
    /// ([`Met::BecameTapped`]).
    #[cold]
    #[inline(never)]
    pub fn became_tapped(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.has_met_for_all(t, slot, Met::BecameTapped)
    }

    /// Has the permanent in `slot` remember `met`, which is true of it whoever asks
    /// ([`Met::Fought`], [`Met::ReceivedExcess`]), in a game with a card that asks.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_met_by_all(&mut self, t: &GameTable, slot: L::Slot, met: Met) -> Result<(), Full> {
        self.note_met(t, slot, &|_, asked, _| asked == met)
    }

    /// Whether `met`, which is remembered for every player, is true of the permanent in `slot`
    /// ([`State::note_met_by_all`]). It asks for a player still in the game, since one who left is
    /// remembered by nothing that happened later, even in their own turn (see CR 800.4a).
    pub fn has_met_for_all(&self, t: &GameTable, slot: L::Slot, met: Met) -> bool {
        (self.players().in_seat_order().next())
            .is_some_and(|player| self.has_met(t, slot, met, player))
    }

    /// Has the permanent in `slot` remember the question `met`, one of the game's, for `player`
    /// alone. [`Full`] as [`State::note_met`] is.
    pub(crate) fn note_met_by(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        met: Met,
        player: Seat,
    ) -> Result<(), Full> {
        let Some(number) = t.tallies().met().iter().position(|&asked| asked == met) else {
            return Ok(());
        };
        let number = u8::try_from(number).map_err(|_| Full::here())?;
        self.remember_met(slot, PlayerSet::only(player), number)
    }

    /// Adds `players` to those for whom the permanent in `slot` met the kind `number`.
    fn remember_met(&mut self, slot: L::Slot, players: PlayerSet, number: u8) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::Met(known, of) = &mut e.memo
                && *of == number
            {
                for player in players.in_seat_order() {
                    known.insert(player);
                }
                return Ok(());
            }
        }
        self.remember(slot, Memo::Met(players, number))
    }

    /// Whether the permanent in `slot` met what `met` asks about this turn, read for `you`. With
    /// no memo of the turn in the game, one AND.
    #[cold]
    #[inline(never)]
    pub(crate) fn has_met(&self, t: &GameTable, slot: L::Slot, met: Met, you: Seat) -> bool {
        (self.memos.of(Kinds::USED_THIS_TURN).iter()).any(|e| {
            e.slot == slot
                && matches!(e.memo, Memo::Met(players, number)
                    if players.contains(you)
                        && t.tallies().met().get(usize::from(number)) == Some(&met))
        })
    }
}
