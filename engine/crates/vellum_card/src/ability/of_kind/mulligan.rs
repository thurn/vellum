//! An action a player may take each time they could take a mulligan.

use crate::ability::{Ability, AbilityKind};
use crate::effect::Effect;
use crate::ids::ZoneSet;

use super::{HandAction, OfKind};

impl Ability {
    /// "Any time you could mulligan and this card is in your hand, you may [take `action`]"
    /// ([CR 103.5b]): "If an effect allows a player to perform an action “any time [that player]
    /// could mulligan,” the player may perform that action at a time they would declare whether they
    /// will take a mulligan. ... If the player performs the action, they then declare whether they
    /// will take a mulligan." The action is the ability's body, carried out with no stack entry and
    /// the card in its owner's hand as its source, and it asks nothing. The ability works in no
    /// zone: the rules read it of the cards in the hand of a player who is to declare. Serum
    /// Powder.
    ///
    /// [CR 103.5b]: https://yawgatog.com/resources/magic-rules/#R1035b
    pub const fn any_time_you_could_mulligan(action: &'static Effect) -> Ability {
        Ability {
            of_kind: OfKind::OpeningHand(HandAction::InsteadOfMulligan),
            zones: ZoneSet::NONE,
            body: crate::Behavior::Data(action),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The action of an ability that a player may take any time they could mulligan
    /// ([`Ability::any_time_you_could_mulligan`]).
    pub const fn mulligan_action(&self) -> Option<&'static Effect> {
        match (self.of_kind, self.body) {
            (OfKind::OpeningHand(HandAction::InsteadOfMulligan), crate::Behavior::Data(action)) => {
                Some(action)
            }
            _ => None,
        }
    }
}
