//! Neighbours of the conditions about players that name one set of them: who has been attacked, who
//! attacked "you", and who is ahead of another opponent.

use vellum_card::{Condition, Players};

use super::super::super::Neighbours;
use super::super::super::targets::Scope;
use super::history::history_parts;
use super::player_condition;

/// `condition` of other players.
pub(super) fn of(
    condition: Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let (who, wrap): (Players, fn(Players) -> Condition) = match condition {
        Condition::BeenAttackedThisStep(who) => (who, Condition::BeenAttackedThisStep),
        Condition::AttackedYouLastTurn(who) => (who, Condition::AttackedYouLastTurn),
        Condition::AttackedYouThisCombat(who) => (who, Condition::AttackedYouThisCombat),
        Condition::HigherLifeThanAnotherOpponent(who) => {
            (who, Condition::HigherLifeThanAnotherOpponent)
        }
        // Another attacker, another player attacked, or the attack the other way round.
        Condition::AttackedPlayerThisTurn { attacker, defender } => {
            let who = |attacker| Condition::AttackedPlayerThisTurn { attacker, defender };
            let whom = |defender| Condition::AttackedPlayerThisTurn { attacker, defender };
            let mut out = player_condition(attacker, who, rebuild, valid);
            out.extend(player_condition(defender, whom, rebuild, valid));
            return out;
        }
        // As above, or a creature of another kind.
        Condition::AttackedPlayerThisTurnWith {
            attacker,
            filter,
            defender,
        } => {
            let who = |attacker, filter| Condition::AttackedPlayerThisTurnWith {
                attacker,
                filter,
                defender,
            };
            let whom = |defender| Condition::AttackedPlayerThisTurnWith {
                attacker,
                filter,
                defender,
            };
            let mut out = history_parts(attacker, filter, who, Scope::Battlefield, rebuild, valid);
            out.extend(player_condition(defender, whom, rebuild, valid));
            return out;
        }
        _ => return Vec::new(),
    };
    player_condition(who, wrap, rebuild, valid)
}
