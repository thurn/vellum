//! "Any player may [pay a cost]. If a player does, [effect]": a step for each player, each
//! offered the same cost, whoever has paid before them.

use super::Ctx;
use crate::effect::{Condition, Effect, Players};

impl Ctx {
    /// "Any player may sacrifice a creature of their choice. If a player does, counter this
    /// spell": every player in turn is offered the cost, and each one who pays it does the
    /// effect. `None` for any other instruction for each player.
    pub(super) fn any_player_may(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let &Effect::Sequence(
            &[
                Effect::MayPay {
                    player: Players::ThatPlayer,
                    cost,
                },
                Effect::If {
                    condition: Condition::Did,
                    then,
                    otherwise: None,
                },
            ],
        ) = effect
        else {
            return None;
        };
        if players != Players::EachPlayer || starting_with_you {
            return None;
        }
        let offered = self.may_pay(Players::ThatPlayer, cost).concat();
        let (_, act) = offered.split_once(" may ")?;
        // The payer is the player the clause is about, so what is theirs is "their".
        let act = act.replace("that player's ", "their ");
        let mut clauses = vec![format!("any player may {act}")];
        let mut then = self.effect(then);
        super::clauses::prefix(&mut then, "if a player does, ");
        clauses.append(&mut then);
        Some(clauses)
    }
}
