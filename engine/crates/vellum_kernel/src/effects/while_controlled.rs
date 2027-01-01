//! Continuous effects that last while a player controls what they affect, and layer changes on
//! spells.
//!
//! Suspend gives a creature spell haste "until you lose control of the spell or the permanent it
//! becomes" (see [CR 702.62a]). That effect begins on a spell, which no layer applies to: the
//! layers apply only to permanents on the battlefield. A permanent spell's layer changes go on
//! with the permanent it becomes (see [CR 400.7a]): "Effects from spells, activated abilities,
//! and triggered abilities that change the characteristics or controller of a permanent spell on
//! the stack continue to apply to the permanent that spell becomes." So a layer change starts on
//! the spell ([`State::start_layer_on_spell`]), and the zone move carries it onto the permanent
//! (`State::carried_effects`). An effect of [`Duration::WhileControlled`] ends once its object's
//! controller is no longer its base controller, the player who cast the spell or put the
//! permanent onto the battlefield ([`State::end_lost_control`]).
//!
//! Reconfigure's rule makes an Equipment stop being a creature "until it becomes unattached
//! from that creature" (see CR 702.151b): an effect of [`Duration::WhileAttached`], which the
//! rules end each time they unattach the permanent or attach it to something else
//! ([`State::end_while_attached`]).
//!
//! "For as long as [this permanent] ..." binds an effect to its source (see [CR 611.2b]): it
//! starts held by the source ([`State::start_bound`], a [`crate::memos::Memo::Holds`] on the
//! source), ends as the source leaves the battlefield (`State::forget_keyed`), and ends at a
//! state-based check once the source untaps or its controller changes, as the duration asks
//! ([`State::end_unbound`]).
//!
//! "For as long as that Aura is attached to it" binds an effect the same way to the attachment,
//! not to the source of the ability: an effect of [`Duration::WhileHolderAttached`] ends as the
//! attachment moves or leaves ([`State::end_while_attached`]). Every effect bound to a permanent
//! ends as that permanent phases out (`State::end_held_by_phasing`), except one that lasts "until
//! [this permanent] leaves the battlefield" ([`Duration::UntilSourceLeaves`]).
//!
//! "For as long as that land has a blight counter on it" binds an effect to the counters of what
//! it affects (see CR 611.2b): an effect of [`Duration::WhileCounter`] ends at a state-based
//! check once that permanent has none ([`State::end_without_counters`]), and as it phases out.
//!
//! "For as long as that creature is enchanted" binds an effect to any quality of what it affects:
//! an effect of [`Duration::WhileMatches`] ends once that permanent no longer passes the filter its
//! card names ([`State::end_unmatched`]), and as it phases out.
//!
//! "For as long as they're the monarch" binds an effect to a player (see CR 611.2b): it ends as
//! the monarch changes ([`State::end_uncrowned`]), in the middle of a resolution too.
//!
//! "For as long as it remains tapped" binds an effect to what it affects the same way: an effect
//! of [`Duration::WhileTapped`] ends at a state-based check once that permanent is untapped
//! ([`State::end_untapped`]), and as it phases out.
//!
//! What a suspected creature has "for as long as it’s suspected" (see CR 701.60c) is an effect of
//! [`Duration::WhileSuspected`] on that creature alone, which ends as an effect makes it no longer
//! suspected ([`State::end_suspected`]).
//!
//! [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
//! [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
//! [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
//!
//! Implements: none. Stores the effects for the rules that say when they end.

use vellum_card::Words;

use crate::bitboard::Bitboard;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue};
use crate::memos::ObjectMarks;
use crate::object::ObjectRef;
use crate::reference::{Permanent, Permanents, Spell};
use crate::rule_changes::RuleId;
use crate::state::State;
use crate::store::{Duration, SeatBoundKind};
use crate::table::GameTable;

use super::{Affects, Continuous, ContinuousEffect, LayerChange, Payload};

impl<L: Layout> State<L> {
    /// Starts a layer change of the card `source` on `spell`, with the next timestamp. Type,
    /// color and keyword changes apply while the object is a spell on the stack, and the change also
    /// applies to the permanent the spell becomes (see CR 400.7a in the module's comment). It ends
    /// with the spell if the spell goes anywhere but the battlefield.
    ///
    /// # Errors
    ///
    /// When the store is full.
    #[cold]
    #[inline(never)]
    pub fn start_layer_on_spell(
        &mut self,
        source: L::Card,
        spell: Spell<L>,
        change: LayerChange<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        let timestamp = self.take_timestamp();
        let object = spell.into();
        let payload = Payload::Layer(change);
        self.effects.entries.push(ContinuousEffect {
            source,
            timestamp,
            duration,
            affected: Affects::object(object),
            payload,
        })?;
        self.effects.kinds.0 |= payload.kind();
        self.keyed.insert(spell.slot());
        Ok(())
    }

    /// Ends each effect of [`Duration::WhileControlled`] whose object a control-changing
    /// effect now gives a controller other than its base controller, and says whether any
    /// ended. The rules call it with the layer results fresh, in a game with a card that starts
    /// such an effect, before any player would receive priority. That way the effect has ended
    /// before the permanent's new controller could attack with it or activate its abilities.
    pub fn end_lost_control(&mut self) -> bool {
        let mut lost = Bitboard::<L::Slot>::EMPTY;
        for e in self.effects.entries.iter() {
            if let (Duration::WhileControlled, Some(object)) = (e.duration, e.affected.as_object())
                && self.controller(object.slot) != self.object(object.slot).base_controller
            {
                lost.insert(object.slot);
            }
        }
        if lost.is_empty() {
            return false;
        }
        let done = self.effects.end(|e| {
            !(e.duration == Duration::WhileControlled
                && e.affected
                    .as_object()
                    .is_some_and(|o| lost.contains(o.slot)))
        });
        self.settle_ended(done);
        done.any
    }

    /// Ends each effect of [`Duration::WhileAttached`] on `permanent`, which is becoming
    /// unattached or attached to something else, and each effect it holds on its host of
    /// [`Duration::WhileHolderAttached`]. Out of line: only the rare paths that move an
    /// attachment call it.
    #[cold]
    #[inline(never)]
    pub fn end_while_attached(&mut self, permanent: Permanent<L>) {
        self.end_held(|slot, duration| {
            slot == permanent.slot() && duration == Duration::WhileHolderAttached
        });
        let affected = Affects::object(ObjectRef::from(permanent));
        let ends = |e: &ContinuousEffect<L>| {
            e.duration == Duration::WhileAttached && e.affected == affected
        };
        if !self.effects.entries.iter().any(ends) {
            return;
        }
        let done = self.effects.end(|e| !ends(e));
        self.settle_ended(done);
    }

    /// Ends each effect bound to a permanent of `phasing`, which is phasing out
    /// (see [CR 702.26f]): "effects with “for as long as” durations that track that permanent
    /// (see rule 611.2b) end when that permanent phases out because they can no longer see it."
    /// "Until [the source] leaves the battlefield" isn't one of them, and goes on (see
    /// [CR 702.26d]): "The phasing event doesn’t actually cause a permanent to change zones".
    ///
    /// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
    /// [CR 702.26f]: https://yawgatog.com/resources/magic-rules/#R70226f
    pub(crate) fn end_held_by_phasing(&mut self, phasing: Bitboard<L::Slot>) {
        self.end_held(|slot, duration| {
            duration != Duration::UntilSourceLeaves && phasing.contains(slot)
        });
        self.end_lapsed(&|_, e| {
            matches!(
                e.duration,
                Duration::WhileTapped
                    | Duration::WhileCounter
                    | Duration::WhileMatches
                    | Duration::WhileSourceTappedAndMatches
            ) && (e.affected.as_object()).is_some_and(|o| phasing.contains(o.slot))
        });
    }

    /// Ends each effect of [`Duration::WhileTapped`] whose permanent is untapped now (see
    /// CR 611.2b in the module's comment). One that ended never starts again, even if the
    /// permanent is tapped again. Says whether any ended. The rules call it as they call
    /// [`State::end_unbound`].
    pub fn end_untapped(&mut self) -> bool {
        self.end_lapsed(&|s, e| {
            e.duration == Duration::WhileTapped
                && (e.affected.as_object()).is_some_and(|o| !s.object(o.slot).is_tapped())
        })
    }

    /// Ends each effect that `lapsed` says has ended, and says whether any did. Each effect it
    /// asks about is on one permanent and has a timestamp that no other effect of its duration has
    /// (`vellum_rules`' `start_on_set`).
    fn end_lapsed(&mut self, lapsed: &dyn Fn(&Self, &ContinuousEffect<L>) -> bool) -> bool {
        let ended: Vec<(u16, Duration)> = (self.effects.entries.iter())
            .filter(|e| lapsed(self, e))
            .map(|e| (e.timestamp, e.duration))
            .collect();
        if ended.is_empty() {
            return false;
        }
        let done = (self.effects).end(|e| !ended.contains(&(e.timestamp, e.duration)));
        self.settle_ended(done);
        done.any
    }

    /// Ends each held effect that `ends` says ends, by the slot of the permanent that holds it
    /// and its duration, and the memo that names it.
    fn end_held(&mut self, ends: impl Fn(L::Slot, Duration) -> bool) {
        if !self.memos.any_holds() {
            return;
        }
        let entries = &self.effects.entries;
        let ended: Vec<u16> = (self.memos.held())
            .filter(|&(slot, timestamp)| {
                entries
                    .iter()
                    .any(|e| e.timestamp == timestamp && ends(slot, e.duration))
            })
            .map(|(_, timestamp)| timestamp)
            .collect();
        if ended.is_empty() {
            return;
        }
        let done = (self.effects)
            .end(|e| !(e.duration.bound_to_source() && ended.contains(&e.timestamp)))
            .and(self.memos.end_holds(|timestamp| ended.contains(&timestamp)));
        self.settle_ended(done);
    }

    /// Ends each effect of [`Duration::WhileAttached`] on a permanent attached to nothing, as
    /// one whose host just left the battlefield is. Out of line: only a move of a permanent
    /// with something attached to it calls it.
    #[cold]
    #[inline(never)]
    pub(crate) fn end_while_unattached(&mut self) {
        let mut loose = Bitboard::<L::Slot>::EMPTY;
        for e in self.effects.entries.iter() {
            if e.duration == Duration::WhileAttached
                && let Some(o) = e.affected.as_object()
                && self.object(o.slot).attachment().is_none()
            {
                loose.insert(o.slot);
            }
        }
        if loose.is_empty() {
            return;
        }
        let done = self.effects.end(|e| {
            !(e.duration == Duration::WhileAttached
                && e.affected
                    .as_object()
                    .is_some_and(|o| loose.contains(o.slot)))
        });
        self.settle_ended(done);
    }

    /// Ends each effect of [`Duration::WhileCounter`] on a permanent that no longer has a counter
    /// of the kind the effect's source card names (see CR 611.2b in the module's comment). One
    /// that ended never starts again, even if the permanent gets such a counter back. Says
    /// whether any ended. The rules call it as they call [`State::end_unbound`].
    pub fn end_without_counters(&mut self, t: &GameTable) -> bool {
        self.end_lapsed(&|s, e| {
            e.duration == Duration::WhileCounter
                && (e.affected.as_object()).is_some_and(|object| {
                    (t.kept_by_counter(e.source))
                        .is_none_or(|kind| s.counters_of(object.slot, kind).is_zero())
                })
        })
    }

    /// Ends each effect of [`Duration::WhileMatches`] or [`Duration::WhileSourceTappedAndMatches`]
    /// on a permanent that no longer passes the
    /// filter the effect's source card names (see CR 611.2b in the module's comment). One that
    /// ended never starts again, even if the permanent passes again. Says whether any ended. The
    /// rules call it with the layer results fresh, as they call [`State::end_unbound`], and also as
    /// permanents leave the battlefield and attachments move, so that a creature whose only Aura
    /// leaves and returns in one resolution was not enchanted in between.
    #[cold]
    #[inline(never)]
    pub fn end_unmatched(&mut self, t: &GameTable) -> bool {
        self.end_lapsed(&|s, e| {
            let Some(object) = e.affected.as_object() else {
                return false;
            };
            if e.duration == Duration::WhileSourceTappedAndMatches {
                // One that nothing holds any more ends in `State::end_unbound`.
                return (s.memos.held())
                    .find(|&(_, timestamp)| timestamp == e.timestamp)
                    .is_some_and(|(source, _)| {
                        !s.keeps_matching_source(t, e.source, source, object.slot)
                    });
            }
            e.duration == Duration::WhileMatches && !s.keeps_matching(t, e.source, object.slot)
        })
    }

    /// Whether the permanent in `slot` compares with the one in `source` as the filter that keeps an
    /// effect of `card` going says ([`GameTable::kept_by_filter`]): the definition check takes only
    /// a comparison of its power with the source's. A permanent that is no creature has power 0.
    pub fn keeps_matching_source(
        &self,
        t: &GameTable,
        card: L::Card,
        source: L::Slot,
        slot: L::Slot,
    ) -> bool {
        let power = |slot: L::Slot| {
            let derived = self.derived(slot);
            if derived.types.intersects(vellum_card::Types::CREATURE) {
                derived.power.to_i64()
            } else {
                0
            }
        };
        t.kept_by_filter(card).is_some_and(|filter| {
            matches!(
                filter,
                vellum_card::Filter::Stat { cmp, .. } if cmp.holds_wide(power(slot), power(source))
            )
        })
    }

    /// Whether the permanent in `slot` passes the filter that keeps an effect of `card` going
    /// ([`GameTable::kept_by_filter`]). The definition check refuses a filter that names a player.
    pub fn keeps_matching(&self, t: &GameTable, card: L::Card, slot: L::Slot) -> bool {
        t.kept_by_filter(card).is_some_and(|filter| {
            filter.matches(self, t, slot, self.controller(slot), &Words::NONE)
        })
    }

    /// Ends each effect that lasts for as long as a player is the monarch whose player no longer is
    /// (see CR 611.2b in the module's comment). Called as the monarch changes, so one that ended
    /// never starts again, even if that player becomes the monarch again in the same resolution.
    #[cold]
    #[inline(never)]
    pub(crate) fn end_uncrowned(&mut self) {
        let monarch = self.holder(vellum_card::PlayerDesignation::Monarch);
        let ends = |e: &ContinuousEffect<L>| matches!(e.duration.seated(), Some((SeatBoundKind::Monarch, p)) if Some(p) != monarch);
        if !self.effects.entries.iter().any(ends) {
            return;
        }
        let done = self.effects.end(|e| !ends(e));
        self.settle_ended(done);
    }

    /// Makes the permanents of `slots` no longer suspected (see CR 701.60a), and ends each effect of
    /// [`Duration::WhileSuspected`] on one of them. Says which of them were suspected.
    #[cold]
    #[inline(never)]
    pub fn end_suspected(&mut self, slots: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        let suspected = slots.filter(|slot| self.marks(slot).contains(ObjectMarks::SUSPECTED));
        if suspected.is_empty() {
            return suspected;
        }
        for slot in suspected.iter() {
            self.unmark(slot, ObjectMarks::SUSPECTED);
        }
        let done = self.effects.end(|e| {
            !(e.duration == Duration::WhileSuspected
                && (e.affected.as_object()).is_some_and(|o| suspected.contains(o.slot)))
        });
        self.settle_ended(done);
        suspected
    }

    /// Ends each effect that goaded a permanent of `slots` until a player's next turn, `goaded`
    /// being the game's number for [`vellum_card::GOADED`] (see CR 701.15a). Says which of them
    /// one ended on.
    #[cold]
    #[inline(never)]
    pub fn end_goads(&mut self, slots: Bitboard<L::Slot>, goaded: RuleId) -> Bitboard<L::Slot> {
        let current = slots.filter(|slot| self.object(slot).on_battlefield());
        let mut ended = Bitboard::EMPTY;
        for slot in current.iter() {
            if !self.goaders(self.object_ref(slot), goaded).is_empty() {
                ended.insert(slot);
            }
        }
        if ended.is_empty() {
            return ended;
        }
        let goads: Vec<_> = (ended.iter())
            .map(|slot| Affects::object(self.object_ref(slot)))
            .collect();
        let done = self
            .effects
            .end(|e| !(e.payload == Payload::Rule(goaded) && goads.contains(&e.affected)));
        self.settle_ended(done);
        ended
    }

    /// Starts `effect` of the card `card`, with a duration bound to `source` (see CR 611.2b
    /// in the module's comment), with the next timestamp: never merged into another entry,
    /// since each source holds its own. `source` holds it from here. The rules have checked
    /// that the duration has begun.
    ///
    /// # Errors
    ///
    /// When the effects or the memos have no room.
    #[cold]
    #[inline(never)]
    pub fn start_bound(
        &mut self,
        source: Permanent<L>,
        card: L::Card,
        effect: Continuous<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        debug_assert!(duration.bound_to_source());
        let timestamp = self.take_timestamp();
        self.push_effect(card, effect, duration, timestamp)?;
        self.hold(source, timestamp)
    }

    /// [`State::start_effect_on_set`] with a duration bound to `source`, as
    /// [`State::start_bound`] starts one effect.
    ///
    /// # Errors
    ///
    /// When the effects or the memos have no room.
    #[cold]
    #[inline(never)]
    pub fn start_bound_on_set(
        &mut self,
        source: Permanent<L>,
        card: L::Card,
        members: Permanents<L>,
        changes: &[LayerChange<L>],
        duration: Duration,
    ) -> Result<(), Full> {
        debug_assert!(duration.bound_to_source());
        let before = self.zones.next_timestamp;
        self.start_effect_on_set(card, members, changes, duration)?;
        // The effect took a timestamp if it began, the one before the next.
        if self.zones.next_timestamp == before {
            return Ok(());
        }
        self.hold(source, self.zones.next_timestamp - 1)
    }

    /// Whether the permanent in `slot` holds an effect that lasts only while it stays tapped
    /// ("for as long as this artifact remains tapped"), one that untapping it would end. Its
    /// controller's untap-step choice reads it ([`crate::pending::Pending::KeepTapped`]).
    pub fn holds_tapped_bound(&self, slot: L::Slot) -> bool {
        if !self.memos.any_holds() {
            return false;
        }
        self.memos
            .held()
            .filter(|&(holder, _)| holder == slot)
            .any(|(_, timestamp)| {
                self.effects
                    .entries
                    .iter()
                    .any(|e| e.timestamp == timestamp && while_tapped(e.duration))
            })
    }

    /// The permanents other than itself that the permanent in `slot` holds by an effect lasting
    /// only while it stays tapped: "for as long as [this] remains tapped" (see CR 611.2b in
    /// the module's comment). Public, since every such effect changes a permanent on the
    /// battlefield. A table outlines them with their source.
    pub fn held_while_tapped(&self, slot: L::Slot) -> impl Iterator<Item = L::Slot> + '_ {
        let mut held = Bitboard::EMPTY;
        let memos = self.memos.any_holds().then(|| self.memos.held());
        for (holder, timestamp) in memos.into_iter().flatten() {
            if holder != slot {
                continue;
            }
            for e in self.effects.entries.iter() {
                if e.timestamp != timestamp || !while_tapped(e.duration) {
                    continue;
                }
                match e.affected {
                    Affects::Object { slot, incarnation } => {
                        if self.is_current(ObjectRef { slot, incarnation }) {
                            held.insert(slot);
                        }
                    }
                    Affects::Set(set) => held |= self.effects.sets.members(set),
                    Affects::Player(_) | Affects::Game => {}
                }
            }
        }
        held.filter(|other| other != slot && self.permanent_at(other).is_some())
            .iter()
    }

    /// Ends each effect bound to a source that its source no longer keeps going: "for as long
    /// as [it] remains tapped" once the source is untapped, "for as long as you control [it]"
    /// once the player the duration names no longer controls it (see CR 611.2b in the module's
    /// comment). One that ended never starts again, even if that player gets the source back.
    /// Says whether any ended. The rules call it with the layer results fresh, in a game with
    /// a card that starts such an effect, before any player would receive priority, as they
    /// call [`State::end_lost_control`]. A source leaving the battlefield ends its effects as
    /// it leaves.
    pub fn end_unbound(&mut self) -> bool {
        if !self.memos.any_holds() {
            return false;
        }
        let mut ended: Vec<u16> = Vec::new();
        for (slot, timestamp) in self.memos.held() {
            let effect = self
                .effects
                .entries
                .iter()
                .find(|e| e.timestamp == timestamp);
            let lapsed = match effect.map(|e| e.duration) {
                // An effect that ended another way (its object left) leaves a memo behind.
                None => true,
                Some(Duration::WhileSourceTapped | Duration::WhileSourceTappedAndMatches) => {
                    !self.object(slot).is_tapped()
                }
                Some(Duration::Seated(bound)) => match bound.kind() {
                    SeatBoundKind::YouControlSource => self.controller(slot) != bound.seat(),
                    SeatBoundKind::YouControlSourceTapped => {
                        self.controller(slot) != bound.seat() || !self.object(slot).is_tapped()
                    }
                    SeatBoundKind::NextTurn
                    | SeatBoundKind::NextEndStep
                    | SeatBoundKind::EndOfNextTurn
                    | SeatBoundKind::DuringNextTurn
                    | SeatBoundKind::EndOfNextUpkeep
                    | SeatBoundKind::NextUpkeep
                    | SeatBoundKind::NextUntapStep
                    | SeatBoundKind::NextTurnsCombat
                    | SeatBoundKind::Monarch => false,
                },
                Some(_) => false,
            };
            if lapsed {
                ended.push(timestamp);
            }
        }
        if ended.is_empty() {
            return false;
        }
        let done = (self.effects)
            .end(|e| !(e.duration.bound_to_source() && ended.contains(&e.timestamp)))
            .and(self.memos.end_holds(|timestamp| ended.contains(&timestamp)));
        self.settle_ended(done);
        done.any
    }
}

/// Whether an effect that its source holds with `duration` ends once the source untaps (see CR
/// 611.2b in the module's comment).
fn while_tapped(duration: Duration) -> bool {
    match duration {
        Duration::WhileSourceTapped | Duration::WhileSourceTappedAndMatches => true,
        Duration::Seated(bound) => bound.kind() == SeatBoundKind::YouControlSourceTapped,
        Duration::EndOfTurn
        | Duration::Indefinite
        | Duration::WhileControlled
        | Duration::WhileAttached
        | Duration::EndOfCombat
        | Duration::WhileSourceHere
        | Duration::UntilSourceLeaves
        | Duration::UntilAnotherExiled
        | Duration::UntilCastFromExile
        | Duration::UntilNextEndStep
        | Duration::WhileCounter
        | Duration::WhileTapped
        | Duration::WhileSuspected
        | Duration::ControllersNextCombat
        | Duration::AddedCombat
        | Duration::EndOfNextTurn
        | Duration::EndOfThisUpkeep
        | Duration::EndOfThisTurnsCombat
        | Duration::UntilPlayerCasts
        | Duration::EndOfTurnOrRolled
        | Duration::WhileTopOfLibrary
        | Duration::ControllersNextTurn
        | Duration::ControllersTurn
        | Duration::WhileStaticApplies
        | Duration::WhileFullText
        | Duration::WhileMatches
        | Duration::UntilTurnedFaceDown
        | Duration::WhileHolderAttached => false,
    }
}
