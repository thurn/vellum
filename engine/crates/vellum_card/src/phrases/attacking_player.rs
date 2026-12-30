//! The player whose creatures attack, and those they may attack.

use crate::{Condition, Filter, Objects, Players};

/// "That attacking player", "attacking player": the active player, who alone declares attackers
/// (see CR 508.1), so only an ability that resolves in the combat it triggered in says it. "That
/// player" of an ability about the player attacked ([`Trigger::attack_group_at_opponent`]) is the
/// one attacked. Breena, the Demagogue.
///
/// [`Trigger::attack_group_at_opponent`]: crate::Trigger::attack_group_at_opponent
pub const ATTACKING_PLAYER: Players =
    Players::Who(&Players::EachPlayer, &Condition::TurnOf(Players::You));

/// "The active player", in a filter on permanents: whose turn it is. Nettling Imp, Siren's
/// Call.
pub const ACTIVE_PLAYER: Players = ATTACKING_PLAYER;

/// "Defending player" in a spell or ability that is about no attacking creature: each defending
/// player of this combat, which is every opponent of the attacking player ([CR 802.2]): "all the
/// attacking player's opponents are defending players during the combat phase." A target that such
/// a player controls has its controller choose which of them it is (see CR 508.5a). It is said
/// before attackers are declared too, so it does not depend on who is attacked. Only what is cast or
/// activated during combat says it. [`Players::DefendingPlayer`] is the one that a creature attacks.
/// Blaze of Glory, False Orders.
///
/// [CR 802.2]: https://yawgatog.com/resources/magic-rules/#R8022
pub const DEFENDING_PLAYERS: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Not(&Condition::TurnOf(Players::You)),
);

impl Players {
    /// "The defending player of this particular attacker": the player that [`Objects::Each`] is
    /// attacking, inside an [`crate::Effect::ForEachObject`] over attackers of players. Each
    /// attacker is read separately (see [CR 508.5]): "If an ability of an attacking creature
    /// refers to a defending player, ... the defending player it's referring to is the player that
    /// creature is attacking". Nobody for a creature that attacks a planeswalker or a battle.
    ///
    /// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
    pub const DEFENDING_PLAYER_OF_EACH: Players = Players::Who(
        &Players::EachPlayer,
        &Condition::Is(Objects::Each, Filter::AttackingPlayer(&Players::You)),
    );
}
