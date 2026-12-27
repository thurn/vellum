//! Damage replacements that a resolved spell or ability started, in the Effects store (see
//! [CR 614.1a]): "Effects that use the word 'instead' are replacement effects." Each is one
//! entry on the player it is about, or, for one that deals damage to a chosen permanent or
//! player instead, on what is dealt it, so that it ends as the permanent leaves. One that
//! deals only the next few damage instead ([`vellum_card::Rewrite::RedirectNext`]) keeps how
//! much is left of it and ends once nothing is ([`State::redirect_with`]).
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! Implements: none. Stores and reads the effects, which the rules apply to damage.

use vellum_card::{ColorChanges, FaceAbility, FaceIx};

use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _, Small, UnsignedNumber as _};
use crate::relayout::slot;
use crate::state::{ObjectRef, State};

use super::{Affects, Kinds, Payload};

/// A resolved [`vellum_card::Effect::ReplaceDamage`]: the instruction, by the face, ability (none
/// for the face's spell) and place among such instructions
/// ([`vellum_card::Ability::damage_change_part`]) on its source card, the player who controlled
/// the spell or ability, and the color words of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageEffect<L: Layout = Small> {
    pub face: FaceIx,
    pub ability: Option<FaceAbility>,
    /// Low 7 bits: `part` (`Ability::damage_change_part`); bit 7: `used_up` (`RedirectNext`).
    part_and_used: u8,
    /// How much an instruction that adds an amount adds ([`vellum_card::Rewrite::PlusAmount`]),
    /// as it was when the instruction resolved (see [CR 611.2d]): "the value of that variable
    /// is determined only once, on resolution." For one that deals the next damage to something
    /// else ([`vellum_card::Rewrite::RedirectNext`]), how much of it is left. For
    /// [`vellum_card::Rewrite::RedirectAllFrom`], the incarnation of `protected_slot`. 0 otherwise.
    ///
    /// [CR 611.2d]: https://yawgatog.com/resources/magic-rules/#R6112d
    pub amount: u16,
    /// The slot of the permanent whose damage is redirected (see CR 614.9), for
    /// [`vellum_card::Rewrite::RedirectAllFrom`]; its incarnation is in `amount`. None otherwise.
    protected_slot: Option<L::Slot>,
    pub controller: Seat,
    pub colors: ColorChanges,
    /// The source of damage its controller chose (see CR 609.7a), or the permanent it became if
    /// chosen as a permanent spell (see CR 400.7c). None if the effect names no chosen source.
    pub from: Option<ObjectRef<L>>,
}

impl<L: Layout> std::hash::Hash for DamageEffect<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.face.hash(h);
        self.ability.hash(h);
        self.part_and_used.hash(h);
        if let Some(protected) = self.protected() {
            true.hash(h);
            protected.hash(h);
        } else {
            false.hash(h);
            self.amount.hash(h);
        }
        self.controller.hash(h);
        self.colors.hash(h);
        self.from.hash(h);
    }
}

impl<L: Layout> DamageEffect<L> {
    const USED_UP_BIT: u8 = 0x80;

    /// Builds a `DamageEffect` for `part` (0..127) with no `used_up` flag and no `protected`
    /// permanent.
    pub const fn new(
        face: FaceIx,
        ability: Option<FaceAbility>,
        part: u8,
        amount: u16,
        controller: Seat,
        colors: ColorChanges,
    ) -> Self {
        debug_assert!(part < Self::USED_UP_BIT);
        Self {
            face,
            ability,
            part_and_used: part,
            amount,
            protected_slot: None,
            controller,
            colors,
            from: None,
        }
    }

    /// Place among [`vellum_card::Effect::ReplaceDamage`] instructions on the source ability.
    #[inline]
    pub const fn part(self) -> u8 {
        self.part_and_used & !Self::USED_UP_BIT
    }

    /// Whether `amount` is what is left of a [`vellum_card::Rewrite::RedirectNext`], which damage
    /// uses up.
    #[inline]
    pub const fn is_used_up(self) -> bool {
        self.part_and_used & Self::USED_UP_BIT != 0
    }

    /// Sets the color words of this effect.
    #[inline]
    #[must_use]
    pub const fn with_colors(mut self, colors: ColorChanges) -> Self {
        self.colors = colors;
        self
    }

    /// Sets the chosen source of damage for this effect.
    #[inline]
    #[must_use]
    pub const fn with_from(mut self, from: Option<ObjectRef<L>>) -> Self {
        self.from = from;
        self
    }

    /// Marks this effect as a consumable [`vellum_card::Rewrite::RedirectNext`].
    #[inline]
    #[must_use]
    pub const fn with_used_up(mut self) -> Self {
        self.part_and_used |= Self::USED_UP_BIT;
        self
    }

    /// The permanent whose damage is redirected (see CR 614.9), for
    /// [`vellum_card::Rewrite::RedirectAllFrom`].
    #[inline]
    pub fn protected(self) -> Option<ObjectRef<L>> {
        self.protected_slot.map(|slot| ObjectRef {
            slot,
            incarnation: self.amount,
        })
    }

    /// Sets the permanent whose damage is redirected by [`vellum_card::Rewrite::RedirectAllFrom`].
    #[inline]
    #[must_use]
    pub fn with_protected(mut self, protected: ObjectRef<L>) -> Self {
        self.protected_slot = Some(protected.slot);
        self.amount = protected.incarnation;
        self
    }

    pub(super) fn relayout<M: Layout>(self) -> DamageEffect<M> {
        DamageEffect {
            face: self.face,
            ability: self.ability,
            part_and_used: self.part_and_used,
            amount: self.amount,
            protected_slot: self.protected_slot.map(slot),
            controller: self.controller,
            colors: self.colors,
            from: self.from.map(|from| ObjectRef {
                slot: slot(from.slot),
                incarnation: from.incarnation,
            }),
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
    /// The permanent chosen to be dealt the damage instead, if the effect redirects it. Then
    /// `player` is the controller of the spell or ability.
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
        let left = u64::from(effect.amount);
        let moved = amount.to_u64().min(left);
        effect.amount = u16::try_from(left - moved).expect("less than was left");
        if effect.amount == 0 {
            self.end_entry(at);
        }
        L::Count::try_from_u64(moved).expect("no more than the damage")
    }
}
