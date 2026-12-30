//! The wording of an opponent chosen at random ([`ChoiceEffect::OpponentAtRandom`]) and of the
//! instructions after it about that opponent, and of the opponents who attack the player an
//! ability is about.

use super::Ctx;
use crate::effect::build::{exists, permanents};
use crate::effect::{ChoiceEffect, Condition, Effect, Objects, Players};
use crate::{Duration, Filter, Governed, Types};

/// Creatures you control that are attacking "that player", read with each opponent as "you".
static ATTACKING_THAT_PLAYER: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::AttackingPlayer(&Players::ThatPlayer),
]));

/// Whether `condition`, read with a player as "you", is that they are attacking "that player".
pub(super) fn attacks_that_player(condition: &Condition) -> bool {
    *condition == exists(&ATTACKING_THAT_PLAYER)
}

impl Ctx {
    /// "Choose an opponent at random", or one "that this creature didn't attack during your last
    /// combat".
    pub(super) fn opponent_at_random(&self, not_attacked_last_combat: bool) -> String {
        if not_attacked_last_combat {
            format!(
                "choose an opponent at random that {} didn't attack during your last combat",
                self.this
            )
        } else {
            "choose an opponent at random".to_owned()
        }
    }

    /// "Choose an opponent with the most life among your opponents".
    pub(super) fn one_with_most_life(&mut self, among: Players) -> String {
        let (one, all) = match among {
            Players::EachOpponent => ("an opponent".to_owned(), "your opponents".to_owned()),
            Players::EachPlayer => ("a player".to_owned(), "all players".to_owned()),
            other => ("a player".to_owned(), self.player(other)),
        };
        format!("choose {one} with the most life among {all}")
    }

    /// "Choose an opponent at random ... This creature attacks that player this combat if able. If
    /// you can't choose an opponent this way, tap this creature."
    pub(super) fn attacks_the_opponent_chosen(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::OpponentAtRandom {
                not_attacked_last_combat,
            }),
            Effect::If {
                condition: Condition::Did,
                then: &Effect::ChangeRule { rule, duration },
                otherwise: Some(otherwise),
            },
        ] = effects
        else {
            return None;
        };
        let (Governed::AttacksPlayerIfAble(attackers), Players::Chosen, Duration::EndOfCombat) =
            (rule.what, rule.players, duration)
        else {
            return None;
        };
        let choose = self.opponent_at_random(not_attacked_last_combat);
        let attackers = self.objects(attackers);
        let otherwise = self.effect(otherwise).join(" and ");
        Some(vec![
            choose,
            format!("{attackers} attacks that player this combat if able"),
            format!("if you can't choose an opponent this way, {otherwise}"),
        ])
    }

    /// "Create a Gold token. Each opponent attacking that player does the same."
    pub(super) fn attackers_do_the_same(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            yours @ Effect::CreateTokens {
                player: Players::You,
                token,
                count,
                arrival,
            },
            Effect::CreateTokens {
                player: Players::Who(Players::EachOpponent, attacking),
                token: their_token,
                count: their_count,
                arrival: their_arrival,
            },
        ] = effects
        else {
            return None;
        };
        if !attacks_that_player(attacking)
            || !std::ptr::eq(token, their_token)
            || count != their_count
            || arrival != their_arrival
        {
            return None;
        }
        let mut clauses = self.effect(&yours);
        clauses.push("each opponent attacking that player does the same".to_owned());
        Some(clauses)
    }

    /// "Attach this Aura to another one of your opponents chosen at random."
    pub(super) fn attach_to_other_random_opponent(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            rest @ ..,
            Effect::Choice(ChoiceEffect::OtherOpponentAtRandom),
            Effect::AttachToPlayer {
                aura: Objects::This,
                player: Players::Chosen,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = Vec::new();
        for effect in rest {
            clauses.extend(self.effect(effect));
        }
        clauses.push(format!(
            "then attach {} to another one of your opponents chosen at random",
            self.this
        ));
        Some(clauses)
    }
}
