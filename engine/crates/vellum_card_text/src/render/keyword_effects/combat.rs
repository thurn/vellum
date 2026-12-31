//! One template per [`CombatEffect`]: what changes in a combat under way.

use super::super::Ctx;
use crate::effect::{CombatEffect, Players};

impl Ctx {
    /// The clauses a [`CombatEffect`] says.
    pub(in crate::render) fn combat_effect(&mut self, effect: CombatEffect) -> Vec<String> {
        match effect {
            CombatEffect::RemoveFromCombat(objects) => {
                vec![format!("remove {} from combat", self.objects(objects))]
            }
            CombatEffect::RemoveFromCombatUnblocking(objects) => {
                vec![format!(
                    "remove {} from combat, and creatures it was blocking that had become \
                     blocked by only that creature this combat become unblocked",
                    self.objects(objects)
                )]
            }
            CombatEffect::SwapWhatTheyBlock(objects) => {
                let who = self.objects(objects);
                vec![
                    format!("choose {who}"),
                    "if each of those creatures could block all creatures that the other is \
                     blocking, remove both of them from combat"
                        .to_owned(),
                    "each one then blocks all creatures the other was blocking".to_owned(),
                ]
            }
            CombatEffect::PhasesAfterFirst(phases) => {
                super::super::added_phases::after_first_combat(phases)
            }
            CombatEffect::EndCombatPhase => vec!["end the combat phase".to_owned()],
            CombatEffect::ReselectAttackTarget {
                attackers,
                optional,
            } => vec![self.reselects(attackers, optional)],
            CombatEffect::ReselectAttackedPlayer(attackers) => vec![format!(
                "you may reselect which player {} is attacking",
                self.objects(attackers)
            )],
            CombatEffect::MoveAttackers { attackers, player } => {
                // The player is named first, as the card's targets are.
                let who = self.player(player);
                let what = self.objects(attackers);
                if matches!(player, Players::Target(_)) {
                    vec![
                        format!("choose {who} and {what}"),
                        "those creatures are now attacking that player".to_owned(),
                    ]
                } else {
                    vec![format!("{what} are now attacking {who}")]
                }
            }
            CombatEffect::AttackAfterControl { player, .. } => vec![format!(
                "if you gain control of a creature this way, tap it, and it's attacking {}",
                self.player(player)
            )],
            CombatEffect::MoveBlocker { blocker } => {
                vec![format!(
                    "remove {} from combat. Creatures it was blocking that hadn't become blocked \
                     by another creature this combat become unblocked, then it blocks an \
                     attacking creature of your choice",
                    self.objects(blocker)
                )]
            }
            CombatEffect::MayMoveBlocker { blocker } => vec![format!(
                "remove {} from combat. Creatures it was blocking that had become blocked by only \
                 that creature this combat become unblocked. You may have it block an attacking \
                 creature of your choice",
                self.objects(blocker)
            )],
            CombatEffect::BecomeAttacking { objects, with } => {
                let who = self.player(with);
                vec![format!(
                    "choose a player or planeswalker {who} is attacking. {} is attacking that \
                     player or planeswalker",
                    self.objects(objects)
                )]
            }
            CombatEffect::ExchangeBlockers(attackers) => vec![
                format!("choose {}", self.objects(attackers)),
                "if each of those creatures could be blocked by all creatures that the other is \
                 blocked by, each creature that's blocking exactly one of those attacking \
                 creatures stops blocking it and is blocking the other attacking creature"
                    .to_owned(),
            ],
        }
    }
}
