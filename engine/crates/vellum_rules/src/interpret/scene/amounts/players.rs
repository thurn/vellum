//! The parts of an amount that ask about players or about the objects of several: an amount read for
//! each player in turn, the players a condition is true of, and what each of them controls.
//!
//! Implements: none. The parent evaluates the amounts.

use vellum_card::{Amount, Objects, Players};
use vellum_kernel::stacks::TokenMultiplicity as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityRef, PendingTrigger};

use super::super::{Known, Scene};

impl<L: Layout> Scene<'_, L> {
    /// The objects the instruction before acted on that `player` controlled as it did.
    pub(super) fn those_under(&self, player: Seat) -> Bitboard<L::Slot> {
        self.registers.controlled[player.index()] & self.registers.outcome.objects
    }

    /// The players who controlled what the instruction before acted on, as it did: of a
    /// sacrifice, those who sacrificed a permanent ([`vellum_card::Players::SacrificedThisWay`]).
    /// A token it sacrificed is still in a graveyard then (see CR 704.5d).
    #[cold]
    #[inline(never)]
    pub(in crate::interpret::scene) fn controllers_of_those(&self) -> PlayerSet {
        let mut who = PlayerSet::NOBODY;
        for player in self.s.players().in_seat_order() {
            if !self.those_under(player).is_empty() {
                who.insert(player);
            }
        }
        who
    }

    /// The objects the instruction before acted on that any of `players` controlled as it did
    /// ([`vellum_card::Objects::ExceptThoseOf`]).
    pub(in crate::interpret::scene) fn those_controlled_by(
        &self,
        players: Players,
    ) -> Bitboard<L::Slot> {
        (self.players(players).in_seat_order()).fold(Bitboard::EMPTY, |all, player| {
            all | self.those_under(player)
        })
    }

    /// How many tokens in `slots` have left the battlefield since an instruction of this
    /// resolution set out to move them, and are no longer counted in their slot's multiplicity.
    pub(in crate::interpret) fn departed_stack_tokens(&self, slots: Bitboard<L::Slot>) -> u64 {
        if !L::Multiplicity::SUPPORTED || self.registers.stacks_left.is_empty() {
            return 0;
        }
        (self.registers.stacks_left.iter())
            .filter(|&&(slot, _)| slots.contains(slot))
            .map(|&(slot, tokens)| tokens.saturating_sub(self.s.multiplicity(slot)))
            .sum()
    }

    /// Count of objects from `Those` controlled by `players` as the instruction set out (CR 608.2h).
    pub(super) fn those_of(&self, players: Players) -> i64 {
        let theirs = |player| self.those_under(player);
        self.players(players)
            .in_seat_order()
            .fold(0i64, |acc, player| {
                let theirs = theirs(player);
                let departed = self.departed_stack_tokens(theirs);
                let present = self.s.each_token(theirs).count();
                let count = i64::try_from(present.saturating_add(departed)).unwrap_or(i64::MAX);
                acc.saturating_add(count)
            })
    }

    /// The mana spent to cast the object in `slot`, in a game with a card that reads it of
    /// any spell, and otherwise 0.
    pub(in crate::interpret::scene) fn kept_mana_spent(&self, slot: L::Slot) -> u32 {
        if self.t.can(crate::table::Capability::ManaSpentOnAnySpell) {
            self.s.mana_spent(slot)
        } else {
            0
        }
    }

    /// The total of `of` over the objects `objects` names, the targets the effect has moved
    /// among them (CR 608.2h).
    #[inline]
    pub(in crate::interpret::scene) fn total(
        &self,
        objects: Objects,
        of: impl Fn(&Self, L::Slot) -> i64,
        known: impl Fn(&Known<L>) -> i64,
    ) -> i64 {
        self.total_dyn(objects, &of, &known)
    }

    fn total_dyn(
        &self,
        objects: Objects,
        of: &dyn Fn(&Self, L::Slot) -> i64,
        known: &dyn Fn(&Known<L>) -> i64,
    ) -> i64 {
        debug_assert!(
            !matches!(objects, Objects::Paid(_)) || !self.paid_gone(),
            "an amount of what a cost took reads its last known row once it is gone (CR 608.2h)"
        );
        let slots = self.objects(objects);
        // See CR 201.5: "Text that refers to the object it's on by name means just that particular
        // object". An ability reading its own source reads one token, even when the slot represents
        // a stack. A per-token instruction reading each token in turn also reads just one.
        // See CR 115.1: "The targets are object(s) and/or player(s) the spell or ability will
        // affect." A proposed target represents one token even before it is split from its stack.
        // A triggered ability reading the object it triggered on likewise reads that one token
        // even before `part_one_token` splits it from its stack (for example, evolve's intervening
        // "if" under CR 702.100a and CR 603.4).
        let one = matches!(
            objects,
            Objects::This | Objects::Target(_) | Objects::TriggeredOn
        ) || (self.registers.each_is_one && objects == Objects::Each);
        let here: i64 = if one {
            slots.one_per_stack().sum(|slot| of(self, slot))
        } else {
            self.s.each_token(slots).fold(0i64, |acc, slot, tokens| {
                let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
                acc.saturating_add(of(self, slot).saturating_mul(tokens))
            })
        };
        here.saturating_add(self.moved(objects).map(known).sum::<i64>())
    }

    /// The value of `amount` read with `player` in the place of "you" ([`Amount::Most`]):
    /// against this scene, as that player's.
    pub(super) fn value_for(&self, player: Seat, amount: Amount) -> Result<i64, Full> {
        self.as_player(player, |theirs| theirs.value(amount))
    }

    /// The greatest or least (`pick`) value of `amount` among `players`, each read in the
    /// place of "you" ([`Amount::Most`], [`Amount::Fewest`]). Zero with no such player.
    pub(super) fn extreme(
        &self,
        players: Players,
        amount: Amount,
        pick: fn(i64, i64) -> i64,
    ) -> Result<i64, Full> {
        let mut named = self.players(players);
        // What happened to those who have left still counts (see CR 800.4i).
        if let Amount::Tally(..) = amount {
            named = self.s.with_departed_actors(players, named);
        }
        let mut each = named.in_seat_order();
        let Some(first) = each.next() else {
            return Ok(0);
        };
        each.try_fold(self.value_for(first, amount)?, |best, player| {
            Ok(pick(best, self.value_for(player, amount)?))
        })
    }

    /// What `read` makes of this scene with `player` in the place of "you".
    pub(in crate::interpret::scene) fn as_player<R>(
        &self,
        player: Seat,
        read: impl FnOnce(&Scene<'_, L>) -> R,
    ) -> R {
        let subject = PendingTrigger {
            of: AbilityRef {
                controller: player.into(),
                ..self.subject.of
            },
            ..*self.subject
        };
        let theirs = Scene {
            s: self.s,
            t: self.t,
            subject: &subject,
            costs: self.costs,
            x: self.x,
            targets: self.targets,
            registers: self.registers,
            words: self.words,
            direct_words: self.direct_words,
        };
        read(&theirs)
    }

    /// How many of `players` have at least `by` more of `amount` than you do.
    #[cold]
    #[inline(never)]
    pub(super) fn players_with_more(
        &self,
        players: Players,
        by: u8,
        amount: Amount,
    ) -> Result<i64, Full> {
        let enough = self.value(amount)?.saturating_add(by.into());
        let mut more = 0;
        for player in self.players(players).in_seat_order() {
            if self.value_for(player, amount)? >= enough {
                more += 1;
            }
        }
        Ok(more)
    }

    /// Those of `players` for whom `condition` holds, read with each as "you": "each player who
    /// doesn't have max speed" ([`vellum_card::Recipients::PlayersWho`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn players_who(
        &self,
        players: Players,
        condition: &vellum_card::Condition,
    ) -> Result<PlayerSet, Full> {
        let mut who = PlayerSet::NOBODY;
        for player in self.players(players).in_seat_order() {
            if self.as_player(player, |theirs| theirs.try_holds(condition))? {
                who.insert(player);
            }
        }
        Ok(who)
    }

    /// Whether the ability's cost took an object that has since left its zone (see CR 400.7) or
    /// phased out (see CR 702.26b).
    pub(crate) fn paid_gone(&self) -> bool {
        self.paid_object()
            .is_some_and(|paid| !self.s.is_present(paid))
    }

    /// What `read` says of the object the ability's cost took as it last existed, from the row
    /// kept as it left (CR 608.2h), or zero with no row.
    #[cold]
    #[inline(never)]
    pub(super) fn departed_paid(
        &self,
        read: impl Fn(&vellum_kernel::state::LastKnown<L>) -> i64,
    ) -> i64 {
        self.paid_object()
            .and_then(|object| self.s.last_known(object))
            .map_or(0, read)
    }
}
