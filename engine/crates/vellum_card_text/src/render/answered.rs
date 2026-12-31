//! A condition that asks about the instruction just before it, said of the player or source that
//! instruction named.

use super::Ctx;
use crate::effect::Objects;
use crate::{Condition, Effect, Players, Recipients};

impl Ctx {
    /// The clauses of `effect`, an [`Effect::If`] that follows `previous`, where its condition is
    /// worded by who acted there. None for any other pair.
    pub(super) fn answered(&mut self, previous: &Effect, effect: &Effect) -> Option<Vec<String>> {
        let &Effect::If { condition, .. } = effect else {
            return None;
        };
        let (said, meant) = match (previous, condition) {
            // "... deals 5 damage to you unless you sacrifice a creature. If it deals damage
            // to you this way, tap it."
            (
                &Effect::Unless {
                    effect:
                        &Effect::DealDamage {
                            to: Recipients::Players(Players::You),
                            ..
                        },
                    ..
                },
                Condition::IsPlayer(Players::You, Players::DamagedThisWay),
            ) => return Some(self.damaged_you(effect)),
            // "Its controller may have it deal damage .... If that player does, ...".
            (
                &Effect::May {
                    player: Players::ControllerOf(Objects::TriggeredOn),
                    ..
                },
                Condition::Did,
            ) => ("if you do", "if that player does"),
            // "For each attacking creature, its controller may pay {1}. If that player doesn't".
            (
                &Effect::MayPay {
                    player: Players::ControllerOf(Objects::Each),
                    ..
                },
                Condition::Not(&Condition::Did),
            ) => ("if you don't", "if that player doesn't"),
            _ => return None,
        };
        let mut clauses = self.effect(effect);
        if let Some(first) = clauses.first_mut() {
            *first = first.replacen(said, meant, 1);
        }
        Some(clauses)
    }

    /// The clauses of `effect`, an [`Effect::If`] that asks whether the source's damage to you
    /// was dealt.
    fn damaged_you(&mut self, effect: &Effect) -> Vec<String> {
        let &Effect::If { condition, .. } = effect else {
            return self.effect(effect);
        };
        let said = format!("if {}", self.condition(condition));
        let mut clauses = self.effect(effect);
        if let Some(first) = clauses.first_mut() {
            *first = first.replacen(&said, "if it deals damage to you this way", 1);
        }
        clauses
    }
}
