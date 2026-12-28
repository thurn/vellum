//! "Up to one target card of each card type".

use super::{TargetKind, TargetSpec};
use crate::effect::Quality;
use crate::filter::Filter;

/// The card types that a card in a player's deck may have ([CR 300.1]): artifact, battle, creature,
/// enchantment, instant, kindred, land, planeswalker and sorcery.
///
/// [CR 300.1]: https://yawgatog.com/resources/magic-rules/#R3001
const CARD_TYPES: u8 = 9;

impl TargetSpec {
    /// "Up to one target [kind] of each card type" ([CR 601.2c]): any number of targets, each of
    /// which takes one of its card types that no other takes. An artifact creature may be the
    /// artifact beside another creature, or the creature beside another artifact. It is
    /// [`TargetSpec::different`] of [`Quality::CardType`]. Uldaros Theorix.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn up_to_one_of_each_card_type(kind: TargetKind, filter: Filter) -> TargetSpec {
        TargetSpec::up_to(CARD_TYPES, kind, filter).different(Quality::CardType)
    }

    /// Whether it is [`TargetSpec::up_to_one_of_each_card_type`].
    pub const fn is_one_of_each_card_type(&self) -> bool {
        matches!(self.different, Some(Quality::CardType))
    }
}
