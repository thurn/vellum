//! Constructors for triggers on a permanent that an opponent has put into a graveyard
//! ([`TriggerEvent::PutIntoGraveyardByOpponent`]) and on a named card that a chosen player draws
//! ([`TriggerEvent::DrawsChosenName`]), and on permanents that become the target of an activated ability.

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
    /// "Whenever one or more [permanents] become the target of an activated ability"
    /// ([`TriggerEvent::BecomeTargetOfActivatedAbility`]), whoever activated it. A triggered
    /// ability does not count. The player is the controller of the ability that targeted. Professor
    /// Hojo.
    pub const fn become_target_of_activated_ability(permanents: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::BecomeTargetOfActivatedAbility,
            Subject::A(permanents),
        )
        .batched()
    }

    /// "Whenever a player or permanent becomes the target of an ability you control"
    /// ([`TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility`]). Loki, God of Mischief.
    pub const PLAYER_OR_PERMANENT_TARGETED_BY_YOUR_ABILITY: Trigger = Trigger::of(
        TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility,
        Subject::A(Filter::Any),
    )
    .whose(Players::You);

    /// "Whenever a spell or ability an opponent controls causes [permanent] to be put into your
    /// graveyard from the battlefield" ([`TriggerEvent::PutIntoGraveyardByOpponent`]): destroyed,
    /// sacrificed or put there as an instruction of a spell or ability that resolves, or as a payment made while
    /// it does. The cost of casting a spell or activating an ability, combat damage and a
    /// state-based action have no such cause, so a creature that an opponent's spell deals lethal
    /// damage does not trigger it. "Your graveyard" asks for the owner of the permanent, whoever
    /// controlled it, and the opponent is one of the ability's controller. The object is the card
    /// in the graveyard ([`crate::Objects::TriggeredOn`]) and the player its owner. Sacred Ground.
    pub const fn put_into_graveyard_by_opponent(permanent: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::PutIntoGraveyardByOpponent,
            Subject::A(permanent),
        )
        .whose(Players::You)
    }

    /// "When the chosen player draws a card with the chosen name"
    /// ([`TriggerEvent::DrawsChosenName`]): the player and the name that the permanent with the
    /// ability chose as it entered. It triggers as each such card is drawn, once for each, before
    /// the next card of the same instruction is. The object is the card and the player the one who
    /// drew it ([`Players::ThatPlayer`]). Booby Trap.
    pub const DRAWS_CHOSEN_NAME: Trigger =
        Trigger::of(TriggerEvent::DrawsChosenName, Subject::A(Filter::Any)).whose(Players::Chosen);
}
