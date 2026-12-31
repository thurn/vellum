//! Neighbours of the instructions that change a combat under way ([`CombatEffect`]).

use vellum_card::{CombatEffect, Effect, KeywordEffect};

use super::super::super::super::operands::objects_in;
use super::super::super::super::{Kind, leak};
use super::given::status;

pub(super) fn neighbours(effect: CombatEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        CombatEffect::RemoveFromCombat(objects) => {
            status(
                objects,
                |it| KeywordEffect::Combat(CombatEffect::RemoveFromCombat(it)),
                add,
            );
        }
        CombatEffect::RemoveFromCombatUnblocking(objects) => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    objects,
                )))),
            );
            status(
                objects,
                |it| KeywordEffect::Combat(CombatEffect::RemoveFromCombatUnblocking(it)),
                add,
            );
        }
        CombatEffect::SwapWhatTheyBlock(objects) => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    objects,
                )))),
            );
            add(
                Kind::SequenceStep,
                "omit the exchange of blocks".to_owned(),
                Effect::NOTHING,
            );
        }
        CombatEffect::EndCombatPhase => add(
            Kind::SequenceStep,
            "omit ending the combat phase".to_owned(),
            Effect::NOTHING,
        ),
        CombatEffect::ReselectAttackTarget {
            attackers,
            optional,
        } => {
            add(
                Kind::SequenceStep,
                "omit reselecting what it attacks".to_owned(),
                Effect::NOTHING,
            );
            let of = |attackers| {
                Effect::Keyword(leak(KeywordEffect::Combat(
                    CombatEffect::ReselectAttackTarget {
                        attackers,
                        optional,
                    },
                )))
            };
            for (name, attackers) in objects_in(attackers, &of) {
                add(Kind::EffectObjects, name, of(attackers));
            }
        }
        CombatEffect::ReselectAttackedPlayer(attackers) => {
            add(
                Kind::SequenceStep,
                "omit reselecting whom it attacks".to_owned(),
                Effect::NOTHING,
            );
            let of = |attackers| {
                Effect::Keyword(leak(KeywordEffect::Combat(
                    CombatEffect::ReselectAttackedPlayer(attackers),
                )))
            };
            for (name, attackers) in objects_in(attackers, &of) {
                add(Kind::EffectObjects, name, of(attackers));
            }
        }
        CombatEffect::MoveAttackers { attackers, player } => {
            add(
                Kind::SequenceStep,
                "omit moving the attackers".to_owned(),
                Effect::NOTHING,
            );
            let of = |attackers| {
                Effect::Keyword(leak(KeywordEffect::Combat(CombatEffect::MoveAttackers {
                    attackers,
                    player,
                })))
            };
            for (name, attackers) in objects_in(attackers, &of) {
                add(Kind::EffectObjects, name, of(attackers));
            }
        }
        CombatEffect::AttackAfterControl { creatures, .. } => {
            add(
                Kind::SequenceStep,
                "omit tapping it and having it attack".to_owned(),
                Effect::NOTHING,
            );
            add(
                Kind::EffectObjects,
                "tap it only".to_owned(),
                Effect::Tap(creatures),
            );
        }
        CombatEffect::MoveBlocker { blocker } => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    blocker,
                )))),
            );
        }
        CombatEffect::MayMoveBlocker { blocker } => {
            add(
                Kind::EffectObjects,
                "remove from combat only".to_owned(),
                Effect::Keyword(leak(KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    blocker,
                )))),
            );
            add(
                Kind::EffectObjects,
                "no new block".to_owned(),
                Effect::Keyword(leak(KeywordEffect::Combat(
                    CombatEffect::RemoveFromCombatUnblocking(blocker),
                ))),
            );
        }
        CombatEffect::BecomeAttacking { .. } => add(
            Kind::SequenceStep,
            "omit joining the attack".to_owned(),
            Effect::NOTHING,
        ),
        CombatEffect::PhasesAfterFirst(phases) => phases_after_first(phases, add),
        CombatEffect::ExchangeBlockers(_) => add(
            Kind::SequenceStep,
            "omit the exchange of blockers".to_owned(),
            Effect::NOTHING,
        ),
    }
}

/// Other phases after the turn's first combat phase.
fn phases_after_first(
    phases: &'static [vellum_card::TurnPhase],
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |phases| {
        let changed = CombatEffect::PhasesAfterFirst(phases);
        Effect::Keyword(leak(KeywordEffect::Combat(changed)))
    };
    super::super::phases::sequences(phases, &build, add);
}
