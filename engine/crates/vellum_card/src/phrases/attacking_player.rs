//! The player whose creatures attack.

use crate::{Condition, Players};

/// "That attacking player", "attacking player": the active player, who alone declares attackers
/// (see CR 508.1), so only an ability that resolves in the combat it triggered in says it. "That
/// player" of an ability about the player attacked ([`Trigger::attack_group_at_opponent`]) is the
/// one attacked. Breena, the Demagogue.
///
/// [`Trigger::attack_group_at_opponent`]: crate::Trigger::attack_group_at_opponent
pub const ATTACKING_PLAYER: Players =
    Players::Who(&Players::EachPlayer, &Condition::TurnOf(Players::You));
