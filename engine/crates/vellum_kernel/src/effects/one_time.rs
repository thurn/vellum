//! Effects that wait for the next time something happens and end with it, in the Effects store:
//! "that player skips their next untap step" (see [CR 614.10a]), "don't untap during that player's
//! next untap step" (see CR 502.3), "during your next untap step, as you untap your permanents, return
//! this land to its owner's hand" (see CR 502.3) and "the next time target creature adapts this turn, it adapts
//! as though it had no +1/+1 counters on it" (see CR 701.46a).
//!
//! [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
//!
//! Implements: none. Stores, finds and ends the effects, which the rules apply.

use crate::Bitboard;
use vellum_card::{TurnPhase, TurnStep, Types};

use super::{Affects, Kinds, Payload};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::reference::Permanent;
use crate::state::State;

/// A part of the turn, or a whole turn, that an effect has a player skip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skip {
    /// One step of that name.
    Step(TurnStep),
    /// One phase of that kind, with every step in it.
    Phase(TurnPhase),
    /// One whole turn.
    Turn,
}

/// What an effect does the next time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OneTime {
    /// The affected player skips the next such step or phase of theirs.
    Skip(Skip),
    /// The affected player's permanents of these types stay tapped through their next untap
    /// step.
    KeepTapped(Types),
    /// Every permanent of these types stays tapped through the affected player's next untap step,
    /// whoever controls it.
    KeepAllTapped(Types),
    /// The affected permanent adapts as though it had no +1/+1 counters.
    AdaptAsBare,
    /// The affected permanent stays tapped through this player's next untap step.
    SkipUntapOf(Seat),
    /// The affected permanent returns to its owner's hand in this player's next untap step, as
    /// they untap their permanents.
    ReturnAsUntaps(Seat),
    /// Damage marked on the affected permanent is removed instead of its destruction
    /// ([`vellum_card::effect::NextTime::SurviveDestruction`]).
    SurviveDestruction,
}

impl<L: Layout> State<L> {
    /// Whether an effect has the active player skip `next`, the step or phase that is about to
    /// begin, which uses it up (see [CR 614.10a]): "If two effects each cause a player to skip their next occurrence, that
    /// player must skip the next two; one effect will be satisfied in skipping the first
    /// occurrence, while the other will remain until another occurrence can be skipped." So the
    /// first to have begun ends. With no such effect in the game, one AND.
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    #[inline]
    pub fn skip_next(&mut self, next: Skip) -> bool {
        self.effects.kinds.0 & Kinds::ONE_TIME != 0
            && self.use_up_one_time(
                Affects::Player(self.turn.active),
                OneTime::Skip(next),
                false,
            )
    }

    /// Whether any player currently has a waiting effect that skips their next turn
    /// ([`Skip::Turn`]). With no one-time effect in the game, one AND.
    #[inline]
    pub fn has_skip_turn(&self) -> bool {
        self.effects.kinds.0 & Kinds::ONE_TIME != 0
            && (self.effects.entries.iter())
                .any(|e| e.payload == Payload::OneTime(OneTime::Skip(Skip::Turn)))
    }

    /// Whether an effect has `player` skip the turn that is about to begin, using up the first
    /// such effect to have begun (see [CR 614.10a]). With no one-time effect in the game, one AND.
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    #[inline]
    pub fn skip_next_turn_for(&mut self, player: Seat) -> bool {
        self.effects.kinds.0 & Kinds::ONE_TIME != 0
            && self.use_up_one_time(Affects::Player(player), OneTime::Skip(Skip::Turn), false)
    }

    /// How many waiting effects have `player` skip their next turn ([`Skip::Turn`]).
    pub fn skip_turns_for(&self, player: Seat) -> usize {
        if self.effects.kinds.0 & Kinds::ONE_TIME == 0 {
            return 0;
        }
        let affected = Affects::<L>::Player(player);
        (self.effects.entries.iter())
            .filter(|e| {
                e.affected == affected && e.payload == Payload::OneTime(OneTime::Skip(Skip::Turn))
            })
            .count()
    }

    /// The card types of the permanents `player` controls that effects keep tapped through their
    /// next untap step (see CR 502.3), none if no effect does. With no such effect in the game,
    /// one AND.
    #[inline]
    pub fn kept_tapped(&self, player: Seat) -> Types {
        self.kept_tapped_by(player, |what| match what {
            OneTime::KeepTapped(types) | OneTime::KeepAllTapped(types) => types,
            OneTime::Skip(_)
            | OneTime::AdaptAsBare
            | OneTime::SurviveDestruction
            | OneTime::SkipUntapOf(_)
            | OneTime::ReturnAsUntaps(_) => Types::NONE,
        })
    }

    /// The card types of the permanents that effects keep tapped through `player`'s next untap
    /// step whoever controls them (see CR 502.3), those of [`State::kept_tapped`] that reach the
    /// permanents of other players. With no such effect in the game, one AND.
    #[inline]
    pub fn all_kept_tapped(&self, player: Seat) -> Types {
        self.kept_tapped_by(player, |what| match what {
            OneTime::KeepAllTapped(types) => types,
            OneTime::KeepTapped(_)
            | OneTime::Skip(_)
            | OneTime::AdaptAsBare
            | OneTime::SurviveDestruction
            | OneTime::SkipUntapOf(_)
            | OneTime::ReturnAsUntaps(_) => Types::NONE,
        })
    }

    /// Every card type that `types` gives for an effect on `player`.
    #[inline]
    fn kept_tapped_by(&self, player: Seat, types: fn(OneTime) -> Types) -> Types {
        if self.effects.kinds.0 & Kinds::ONE_TIME == 0 {
            return Types::NONE;
        }
        let affected = Affects::<L>::Player(player);
        (self.effects.entries.iter())
            .filter(|e| e.affected == affected)
            .fold(Types::NONE, |all, e| {
                if let Payload::OneTime(what) = e.payload {
                    all.union(types(what))
                } else {
                    all
                }
            })
    }

    /// The permanents that effects naming them keep tapped through `player`'s next untap step
    /// (see CR 502.3), whoever controls them now. With no such effect in the game, one AND.
    #[inline]
    pub fn named_kept_tapped(&self, player: Seat) -> Bitboard<L::Slot> {
        self.named_one_time(OneTime::SkipUntapOf(player))
    }

    /// The permanents that return to their owners' hands as `player` untaps their permanents in
    /// their next untap step (see CR 502.3), whoever controls them now. The active player's
    /// effects end, since they were all about this untap step. With no such effect in the game,
    /// one AND.
    pub fn take_returning_as_untaps(&mut self, player: Seat) -> Bitboard<L::Slot> {
        let what = OneTime::ReturnAsUntaps(player);
        let named = self.named_one_time(what);
        if !named.is_empty() {
            let done = self.effects.end(|e| e.payload != Payload::OneTime(what));
            self.settle_ended(done);
        }
        named
    }

    /// The permanents an effect does `what` to the next time.
    #[inline]
    fn named_one_time(&self, what: OneTime) -> Bitboard<L::Slot> {
        let mut named = Bitboard::EMPTY;
        if self.effects.kinds.0 & Kinds::ONE_TIME == 0 {
            return named;
        }
        for e in self.effects.entries.iter() {
            if e.payload == Payload::OneTime(what)
                && let Some(object) = e.affected.as_object()
            {
                named.insert(object.slot);
            }
        }
        named
    }

    /// Ends every effect that keeps permanents tapped in the active player's untap step: they
    /// were all about that player's next one.
    pub fn use_up_kept_tapped(&mut self) {
        let active = self.turn.active;
        if self.kept_tapped(active).is_empty() && self.named_kept_tapped(active).is_empty() {
            return;
        }
        let affected = Affects::<L>::Player(active);
        let named = Payload::OneTime(OneTime::SkipUntapOf(active));
        let done = self.effects.end(|e| {
            e.payload != named
                && (e.affected != affected
                    || !matches!(
                        e.payload,
                        Payload::OneTime(OneTime::KeepTapped(_) | OneTime::KeepAllTapped(_))
                    ))
        });
        self.settle_ended(done);
    }

    /// Whether the permanent in `slot`, which adapts now, does so as though it had no +1/+1
    /// counters. Every effect that says so was about this time, so all of them end. With no such
    /// effect in the game, one AND.
    #[inline]
    pub fn adapts_as_bare(&mut self, slot: L::Slot) -> bool {
        self.effects.kinds.0 & Kinds::ONE_TIME != 0
            && self.use_up_one_time(
                Affects::object(self.object_ref(slot)),
                OneTime::AdaptAsBare,
                true,
            )
    }

    /// The card of the effect that would remove the damage marked on `permanent` instead of the next
    /// destruction of it, the first to have begun of several. With none in the game, one AND.
    #[inline]
    pub fn survives_destruction(&self, permanent: Permanent<L>) -> Option<L::Card> {
        let affected = Affects::object(permanent.into());
        (self.effects.of(Kinds::ONE_TIME).iter())
            .find(|e| {
                e.payload == Payload::OneTime(OneTime::SurviveDestruction) && e.affected == affected
            })
            .map(|e| e.source)
    }

    /// Uses up the effect that [`State::survives_destruction`] finds, and leaves any other. Returns
    /// whether there was one.
    pub fn use_survival(&mut self, permanent: Permanent<L>) -> bool {
        let affected = Affects::object(permanent.into());
        self.use_up_one_time(affected, OneTime::SurviveDestruction, false)
    }

    /// Ends the first effect to have begun that does `what` to `affected`, or `all` of them, and
    /// says whether there was one.
    #[cold]
    #[inline(never)]
    fn use_up_one_time(&mut self, affected: Affects<L>, what: OneTime, all: bool) -> bool {
        let found = (self.effects.entries.iter())
            .find(|e| e.affected == affected && e.payload == Payload::OneTime(what))
            .map(|e| e.timestamp);
        let Some(first) = found else {
            return false;
        };
        let done = self.effects.end(|e| {
            e.affected != affected
                || e.payload != Payload::OneTime(what)
                || !(all || e.timestamp == first)
        });
        self.settle_ended(done);
        true
    }
}
