//! The wordings of discover ([`Effect::Discover`]): who discovers, for what value, and what is said
//! of the discovered card.

use super::Ctx;
use super::clauses::prefix;
use crate::effect::{Amount, Effect, Objects, Players};
use crate::trigger::{Act, TriggerEvent};

impl Ctx {
    /// "Discover 10", "discover X, where X is that spell's mana value" or "that player discovers X,
    /// where X is its mana value", then what follows of the discovered card.
    pub(super) fn discover(
        &mut self,
        player: Players,
        value: Amount,
        then: Option<&Effect>,
    ) -> Vec<String> {
        // The owner or controller of a target has been named by the instruction that moved it.
        let named = matches!(
            player,
            Players::OwnerOf(Objects::Target(_)) | Players::ControllerOf(Objects::Target(_))
        );
        let again = value == Amount::Carried
            && matches!(self.trigger.map(|trigger| trigger.event),
                Some(TriggerEvent::Acts(acts)) if acts.has(Act::Discovers));
        let value = if again {
            "again for the same value".to_owned()
        } else {
            match value {
                Amount::Fixed(n) => n.to_string(),
                Amount::X => "X".to_owned(),
                Amount::ManaValue(Objects::Target(_)) if named => {
                    "X, where X is its mana value".to_owned()
                }
                other => format!("X, where X is {}", self.amount(other)),
            }
        };
        let mut clauses = vec![if named {
            format!("that player discovers {value}")
        } else {
            self.clause(player, ("discover", "discovers"), |_| value)
        }];
        if let Some(then) = then {
            let mut more = self.effect(then);
            let said = match below(then) {
                Some(n) => format!("if the discovered card's mana value is less than {n}, "),
                None => "if you discovered a card, ".to_owned(),
            };
            prefix(&mut more, &said);
            clauses.extend(more);
        }
        clauses
    }
}

/// N, where `then` makes as many tokens as the discovered card's mana value is less than N, so that
/// it does nothing for a card of mana value N or more.
fn below(then: &Effect) -> Option<u8> {
    if let Effect::CreateTokens {
        count: Amount::Difference(&Amount::Fixed(n), &Amount::ThatMany),
        ..
    } = *then
    {
        Some(n)
    } else {
        None
    }
}
