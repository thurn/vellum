//! Damage replacements that a resolved spell or ability started, in the Effects store (see
//! [CR 614.1a]): "Effects that use the word 'instead' are replacement effects." Each is one
//! entry on the player it is about, or, for one that deals damage to a chosen permanent or
//! player instead, on what is dealt it, so that it ends as the permanent leaves. One that
//! deals only the next few damage instead ([`vellum_card::Rewrite::RedirectNext`]) keeps how
//! much is left of it and ends once nothing is ([`State::redirect_with`]). One that deals the damage of
//! the next event instead ([`vellum_card::Rewrite::RedirectNextEvent`]) ends once the damage has been
//! dealt ([`State::end_damage_effect`]). One that destroys a permanent instead of the next damage to
//! it ([`vellum_card::Rewrite::DestroyInsteadOnce`]) is on that permanent, and ends as it applies.
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! Implements: none. Stores and reads the effects, which the rules apply to damage.

use vellum_card::{FaceAbility, FaceIx};

use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _, Small, UnsignedNumber as _};
use crate::relayout::slot;
use crate::stack::AS_PRINTED;
use crate::state::{ObjectRef, State};

use super::{Affects, Kinds, Payload, ShieldLimit};

/// A resolved [`vellum_card::Effect::ReplaceDamage`]: the instruction, by the face, ability (none
/// for the face's spell) and place among such instructions
/// ([`vellum_card::Ability::damage_change_part`]) on its source card, the player who controlled
/// the spell or ability, and the color words of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageEffect<L: Layout = Small> {
    pub face: FaceIx,
    pub ability: Option<FaceAbility>,
    /// Low 7 bits: its place among such instructions of the ability. Bit 7: whether it is everyone's
    /// ([`DamageEffect::is_everyones`]).
    part: u8,
    /// How much is left of one that deals the next damage to something else
    /// ([`vellum_card::Rewrite::RedirectNext`]), which ends once nothing is. 0 for any other.
    left: u8,
    /// How much an instruction that adds an amount adds ([`vellum_card::Rewrite::PlusAmount`]),
    /// as it was when the instruction resolved (see [CR 611.2d]): "the value of that variable
    /// is determined only once, on resolution." With a `protected_slot`, its incarnation. With some
    /// `left` and no `protected_slot`, one more than the seat of the player it is about
    /// ([`DamageEffect::covered_player`]). 0 otherwise.
    ///
    /// [CR 611.2d]: https://yawgatog.com/resources/magic-rules/#R6112d
    pub amount: u16,
    /// The slot of the one permanent whose damage is redirected (see CR 614.9), whose incarnation is
    /// in `amount` ([`DamageEffect::protected`]). Or of the spell or permanent that began the effect,
    /// for one that does something with it ([`DamageEffect::maker`]).
    protected_slot: Option<L::Slot>,
    /// The slot and the incarnation of the chosen source ([`DamageEffect::from`]), or none and 0.
    /// They are laid out singly, which leaves no padding, so that a Small effect stays at 24 bytes.
    from_slot: Option<L::Slot>,
    from_incarnation: u16,
    pub controller: Seat,
    /// The words of its text, by their index among the state's captured ones ([`State::words_by`]).
    pub words: u8,
}

impl<L: Layout> std::hash::Hash for DamageEffect<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.face.hash(h);
        self.ability.hash(h);
        self.part.hash(h);
        self.left.hash(h);
        if let Some(protected) = self.protected() {
            true.hash(h);
            protected.hash(h);
        } else {
            false.hash(h);
            self.amount.hash(h);
        }
        self.controller.hash(h);
        self.words.hash(h);
        self.from().hash(h);
    }
}

impl<L: Layout> DamageEffect<L> {
    const EVERYONES_BIT: u8 = 0x80;

    /// The effect of the instruction at `part` (0..128), about damage from any source.
    pub const fn new(
        face: FaceIx,
        ability: Option<FaceAbility>,
        part: u8,
        amount: u16,
        controller: Seat,
    ) -> Self {
        debug_assert!(part < Self::EVERYONES_BIT);
        Self {
            face,
            ability,
            part,
            left: 0,
            amount,
            protected_slot: None,
            from_slot: None,
            from_incarnation: 0,
            controller,
            words: AS_PRINTED,
        }
    }

    /// Place among [`vellum_card::Effect::ReplaceDamage`] instructions on the source ability.
    #[inline]
    pub const fn part(self) -> u8 {
        self.part & !Self::EVERYONES_BIT
    }

    /// Whether damage from `source` to any permanent of `player` uses it up: it is a
    /// [`vellum_card::Rewrite::RedirectNext`] about that player and their permanents, not about one
    /// permanent.
    pub(super) fn is_shared_by(self, player: Seat, source: ObjectRef<L>) -> bool {
        self.left != 0
            && self.controller == player
            && self.protected_slot.is_none()
            && self.covered_player().is_none()
            && self.from().is_none_or(|from| from == source)
    }

    /// Sets the words of this effect ([`State::capture_ability_words`]).
    #[inline]
    #[must_use]
    pub const fn with_words(mut self, words: u8) -> Self {
        self.words = words;
        self
    }

    /// The source of damage its controller chose (see CR 609.7a), or the permanent it became if
    /// chosen as a permanent spell (see CR 400.7c). None if the effect names no chosen source.
    #[inline]
    pub fn from(self) -> Option<ObjectRef<L>> {
        self.from_slot.map(|slot| ObjectRef {
            slot,
            incarnation: self.from_incarnation,
        })
    }

    /// Sets the chosen source of damage for this effect.
    #[inline]
    #[must_use]
    pub fn with_from(mut self, from: Option<ObjectRef<L>>) -> Self {
        self.from_slot = from.map(|from| from.slot);
        self.from_incarnation = from.map_or(0, |from| from.incarnation);
        self
    }

    /// The damage still covered by a limited redirection (see CR 614.9), zero for other effects.
    #[must_use]
    pub const fn remaining(self) -> u8 {
        self.left
    }

    /// Makes this effect a [`vellum_card::Rewrite::RedirectNext`] of the next `left` damage.
    #[inline]
    #[must_use]
    pub const fn with_left(mut self, left: u8) -> Self {
        self.left = left;
        self
    }

    /// Whether it changes damage from any source to anything, so that it lasts though the player it is
    /// kept for leaves the game: only effects that give a player control end then (see CR 800.4a).
    #[inline]
    pub const fn is_everyones(self) -> bool {
        self.part & Self::EVERYONES_BIT != 0
    }

    /// Marks this effect as one from any source to anything ([`DamageEffect::is_everyones`]).
    #[inline]
    #[must_use]
    pub const fn with_everyones(mut self) -> Self {
        self.part |= Self::EVERYONES_BIT;
        self
    }

    /// The one permanent whose damage is redirected (see CR 614.9). None if the effect is about
    /// damage to a player or to any permanent of a kind.
    #[inline]
    pub fn protected(self) -> Option<ObjectRef<L>> {
        self.protected_slot.map(|slot| ObjectRef {
            slot,
            incarnation: self.amount,
        })
    }

    /// Sets the one permanent whose damage is redirected.
    #[inline]
    #[must_use]
    pub fn with_protected(mut self, protected: ObjectRef<L>) -> Self {
        self.protected_slot = Some(protected.slot);
        self.amount = protected.incarnation;
        self
    }

    /// The spell that also deals the damage ([`vellum_card::Rewrite::AlsoDealtToController`]), or the
    /// permanent that loses counters instead of it ([`vellum_card::Rewrite::RemoveCountersInstead`]), as
    /// it was when the effect began. Neither rewrite redirects the damage to one permanent, so it is
    /// kept where [`DamageEffect::protected`] is, and only a reader of those rewrites asks.
    #[inline]
    pub fn maker(self) -> Option<ObjectRef<L>> {
        self.protected()
    }

    /// Sets the spell or permanent that began the effect ([`DamageEffect::maker`]).
    #[inline]
    #[must_use]
    pub fn with_maker(self, maker: ObjectRef<L>) -> Self {
        self.with_protected(maker)
    }

    /// The one target player whose next damage a [`vellum_card::Rewrite::RedirectNext`] deals to
    /// something else. None if it is about a permanent, or about its controller and their permanents.
    #[inline]
    pub fn covered_player(self) -> Option<Seat> {
        if self.left == 0 || self.protected_slot.is_some() {
            return None;
        }
        let seat = self.amount.checked_sub(1)?;
        u8::try_from(seat).ok().and_then(Seat::try_new)
    }

    /// Sets the one player whose next damage is dealt to something else.
    #[inline]
    #[must_use]
    pub const fn with_covered_player(mut self, player: Seat) -> Self {
        self.amount = player as u16 + 1;
        self
    }

    pub(super) fn relayout<M: Layout>(self) -> DamageEffect<M> {
        DamageEffect {
            face: self.face,
            ability: self.ability,
            part: self.part,
            left: self.left,
            amount: self.amount,
            protected_slot: self.protected_slot.map(slot),
            from_slot: self.from_slot.map(slot),
            from_incarnation: self.from_incarnation,
            controller: self.controller,
            words: self.words,
        }
    }
}

/// A [`DamageEffect`] in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageEffectAt<L: Layout = Small> {
    /// Its place among the store's entries, which [`State::redirect_with`] takes back.
    pub at: usize,
    /// The card whose spell or ability started it.
    pub source: L::Card,
    /// When it began: what tells it from another, as entries before it end.
    pub timestamp: u16,
    /// The player it is about, "that player", or the controller of the spell or ability for one
    /// about damage to any permanent or player. For a [`vellum_card::Rewrite::RedirectNext`] to a
    /// player, the one who is dealt the damage instead.
    pub player: Seat,
    /// The permanent the effect is on, whose rewrite says why: the one chosen to be dealt the
    /// damage instead, if the effect redirects it, or the one that is destroyed instead of being
    /// dealt it ([`vellum_card::Rewrite::DestroyInsteadOnce`]), or the one whose own next damage it
    /// changes ([`vellum_card::Rewrite::MultiplyNext`]). Then `player` is the controller of the spell
    /// or ability.
    pub to: Option<ObjectRef<L>>,
    pub effect: DamageEffect<L>,
}

impl<L: Layout> State<L> {
    /// Whether a resolved effect may prevent or change damage: a prevention shield or a
    /// [`DamageEffect`] is in force. One AND.
    #[inline]
    pub fn has_damage_effects(&self) -> bool {
        self.effects.kinds.0 & (Kinds::PREVENTION | Kinds::DAMAGE) != 0
    }

    /// The damage replacements in force that resolved spells and abilities started, in the
    /// order they began. With none, one AND.
    #[inline]
    pub fn damage_effects(&self) -> impl Iterator<Item = DamageEffectAt<L>> + '_ {
        (self.effects.of(Kinds::DAMAGE).iter().enumerate()).filter_map(|(at, e)| {
            let Payload::Damage(effect) = e.payload else {
                return None;
            };
            let (player, to) = match e.affected {
                Affects::Player(player) => (player, None),
                Affects::Object { slot, incarnation } => {
                    (effect.controller, Some(ObjectRef { slot, incarnation }))
                }
                Affects::Set(_) | Affects::Game => return None,
            };
            Some(DamageEffectAt {
                at,
                source: e.source,
                timestamp: e.timestamp,
                player,
                to,
                effect,
            })
        })
    }

    /// Ends the damage replacement ([`DamageEffectAt::timestamp`]) or the prevention shield
    /// ([`super::ShieldAt::timestamp`]) that began at `timestamp`, if it is still in force. One for the
    /// next time that one source would deal damage applies to all that the source deals at that time,
    /// to however many recipients (see CR 615.8), so the rules end it here once all of that damage has
    /// met it.
    pub fn end_damage_effect(&mut self, timestamp: u16) {
        let mut entries = self.effects.entries.as_slice().iter();
        let at = entries.position(|e| {
            e.timestamp == timestamp
                && matches!(e.payload, Payload::Damage(_) | Payload::Prevent(_))
        });
        if let Some(at) = at {
            self.end_entry(at);
        }
    }

    /// Whether a shield or a redirection in force applies to the next N damage, or a shield to the next
    /// time that any of several sources would deal some ([`super::Shield::is_for_next_of_several`]), so
    /// a player may choose which of the damage dealt at one time it applies to (see CR 615.7). One AND while no resolved
    /// effect prevents or changes damage.
    #[inline]
    pub fn limits_next_damage(&self) -> bool {
        self.has_damage_effects()
            && (0..self.effects.entries.as_slice().len())
                .any(|at| self.left_of_next_damage(at).is_some() || self.is_for_next_of_several(at))
    }

    /// Whether the effect at `at` is a shield for the next time that any of several sources would deal
    /// damage.
    pub fn is_for_next_of_several(&self, at: usize) -> bool {
        matches!(self.effects.entries.as_slice()[at].payload, Payload::Prevent(shield)
            if shield.is_for_next_of_several())
    }

    /// How much is left of the shield or redirection at `at` that applies to the next N damage, or none
    /// for an effect with no such amount.
    pub fn left_of_next_damage(&self, at: usize) -> Option<L::Count> {
        let payload = &self.effects.entries.as_slice().get(at)?.payload;
        if let Payload::Prevent(shield) = payload {
            return match shield.limit {
                ShieldLimit::Next(left) => Some(left),
                ShieldLimit::All
                | ShieldLimit::NextTime
                | ShieldLimit::NextTimeAllBut(_)
                | ShieldLimit::NextTimeHalf
                | ShieldLimit::NextTimeUpTo(_) => None,
            };
        }
        let Payload::Damage(effect) = payload else {
            return None;
        };
        (effect.left > 0).then(|| L::Count::from(effect.left))
    }

    /// The object that the shield or redirection at `at` is on, or none when it is on a player.
    pub fn shield_on(&self, at: usize) -> Option<L::Slot> {
        match self.effects.entries.as_slice().get(at)?.affected {
            Affects::Object { slot, .. } => Some(slot),
            Affects::Player(_) | Affects::Game | Affects::Set(_) => None,
        }
    }

    /// Uses the redirection of the next damage at `at` ([`DamageEffectAt::at`]) for `amount`
    /// damage, and returns how much of that it deals to something else. It loses as much, as a
    /// shield that prevents the next damage does (see CR 615.7), and ends once nothing is left.
    ///
    /// # Panics
    ///
    /// When the entry at `at` is no change of damage.
    pub fn redirect_with(&mut self, at: usize, amount: L::Count) -> L::Count {
        let Payload::Damage(effect) = &mut self.effects.entries.as_mut_slice()[at].payload else {
            panic!("no change of damage at {at}");
        };
        let left = u64::from(effect.left);
        let moved = amount.to_u64().min(left);
        effect.left = u8::try_from(left - moved).expect("less than was left");
        if effect.left == 0 {
            self.end_entry(at);
        }
        L::Count::try_from_u64(moved).expect("no more than the damage")
    }
}
