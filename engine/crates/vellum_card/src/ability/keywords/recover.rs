//! Recover ([CR 702.59]), a triggered ability of a card in a graveyard: as a creature is put into
//! that graveyard from the battlefield, the card's owner pays to take the card back or exiles it.
//!
//! [CR 702.59]: https://yawgatog.com/resources/magic-rules/#R70259

use crate::Ability;
use crate::characteristics::Types;
use crate::cost::Cost;
use crate::effect::{Effect, KeywordEffect, Players};
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger, TriggerEvent};

use super::OfKind;

/// When recover triggers: "When a creature is put into your graveyard from the battlefield". A
/// card goes to its owner's graveyard whoever controlled it (see CR 400.3), so the creature is
/// one you own.
pub(crate) static RECOVER_TRIGGER: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Owned(&Players::You),
    ])),
);

/// What recover does, with its ability's cost.
static RECOVER_EFFECT: Effect = Effect::Keyword(&KeywordEffect::Recover);

impl Ability {
    /// Recover ([CR 702.59a]), with its cost: "Recover is a triggered ability that functions only
    /// while the card with recover is in a player's graveyard. “Recover [cost]” means “When a
    /// creature is put into your graveyard from the battlefield, you may pay [cost]. If you do,
    /// return this card from your graveyard to your hand. Otherwise, exile this card.”" The
    /// ability holds the cost, which its effect ([`KeywordEffect::Recover`]) reads as it
    /// resolves: mana alone, or half your life, rounded up. Controvert, Garza's Assassin and
    /// Krovikan Rot have it.
    ///
    /// [CR 702.59a]: https://yawgatog.com/resources/magic-rules/#R70259a
    pub const fn recover(cost: Cost) -> Ability {
        Ability {
            of_kind: OfKind::Recover,
            cost,
            ..Ability::triggered(&RECOVER_TRIGGER)
                .in_graveyard()
                .effect(&RECOVER_EFFECT)
        }
    }

    /// Whether this is recover's ability ([`Ability::recover`]), whatever its cost.
    pub const fn is_recover(&self) -> bool {
        matches!(self.of_kind, OfKind::Recover)
    }
}
