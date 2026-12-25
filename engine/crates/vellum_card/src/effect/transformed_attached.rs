//! How a card returns to the battlefield transformed and attached to something.

use super::{Objects, Players, Recipients};

/// "Return [cards] to the battlefield transformed under [player's] control attached to [host]"
/// ([`crate::Effect::ReturnTransformedAttached`]), as Radiant Grace returns to enchant an opponent
/// with its back face up. The host is one the effect names, never one its controller chooses, and
/// it is a player, a permanent, or the one target that may be either.
///
/// An Aura that can't legally enchant that host stays where it is ([CR 303.4i]): "If an effect
/// attempts to put an Aura onto the battlefield attached to either an object or player it can't
/// legally enchant or an object or player that is undefined, the Aura remains in its current zone,
/// unless that zone is the stack."
///
/// [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TransformedAttached {
    pub cards: Objects,
    pub under: Players,
    pub to: Recipients,
}

impl TransformedAttached {
    /// Whether the card definition check accepts whom it names: one player's control, and one
    /// kind of host or one target of either kind.
    pub(crate) const fn names_one_host(&self) -> bool {
        matches!(
            self.to,
            Recipients::Players(
                Players::You
                    | Players::Target(_)
                    | Players::ControllerOf(_)
                    | Players::OwnerOf(_)
                    | Players::Enchanted
                    | Players::ThatPlayer
                    | Players::DefendingPlayer
                    | Players::Chosen
            ) | Recipients::Permanents(_)
                | Recipients::Both(Players::Target(_), Objects::Target(_))
        )
    }
}
