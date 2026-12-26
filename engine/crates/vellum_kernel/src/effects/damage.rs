//! Damage replacements that a resolved spell or ability started, in the Effects store (see
//! [CR 614.1a]): "Effects that use the word 'instead' are replacement effects." Each is one
//! entry on the player it is about, or, for one that deals damage to a chosen permanent
//! instead, on that permanent, so that it ends as the permanent leaves.
//!
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//!
//! Implements: none. Stores and reads the effects, which the rules apply to damage.

use vellum_card::{ColorChanges, FaceAbility, FaceIx};

use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::state::{ObjectRef, State};

use super::{Affects, Kinds, Payload};

/// A resolved [`vellum_card::Effect::ReplaceDamage`]: the instruction, by the face, ability (none
/// for the face's spell) and place among such instructions
/// ([`vellum_card::Ability::damage_change_part`]) on its source card, the player who controlled
/// the spell or ability, and the color words of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DamageEffect {
    pub face: FaceIx,
    pub ability: Option<FaceAbility>,
    pub part: u8,
    /// How much an instruction that adds an amount adds ([`vellum_card::Rewrite::PlusAmount`]),
    /// as it was when the instruction resolved (see [CR 611.2d]): "the value of that variable
    /// is determined only once, on resolution." 0 for any other.
    ///
    /// [CR 611.2d]: https://yawgatog.com/resources/magic-rules/#R6112d
    pub plus: u16,
    pub controller: Seat,
    pub colors: ColorChanges,
}

/// A [`DamageEffect`] in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageEffectAt<L: Layout = Small> {
    /// The card whose spell or ability started it.
    pub source: L::Card,
    /// When it began: what tells it from another, as entries before it end.
    pub timestamp: u16,
    /// The player it is about, "that player", or the controller of the spell or ability for one
    /// about damage to any permanent or player.
    pub player: Seat,
    /// The permanent chosen to be dealt the damage instead, if the effect redirects it. Then
    /// `player` is the controller of the spell or ability.
    pub to: Option<ObjectRef<L>>,
    pub effect: DamageEffect,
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
        (self.effects.of(Kinds::DAMAGE).iter()).filter_map(|e| {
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
                source: e.source,
                timestamp: e.timestamp,
                player,
                to,
                effect,
            })
        })
    }
}
