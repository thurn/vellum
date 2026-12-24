//! What an instruction that a player may carry out says: "you may draw a card", "that player
//! may ...", "target opponent may have you create ...".

use super::super::Ctx;
use super::super::clauses::prefix;
use crate::cost::{Cost, CostAction, CostPart};
use crate::effect::{Effect, Players};

impl Ctx {
    /// "You may pay {1}", "you may collect evidence 3" (CR 701.59a), "you may tap two untapped
    /// creatures and/or Treasures you control", "you may sacrifice three other nonland permanents",
    /// or "you may pay {4}{U}{U}{B}{B} and exile eight cards from your graveyard".
    pub(super) fn may_pay(&mut self, player: Players, cost: Cost) -> Vec<String> {
        self.may = true;
        let (verb, what) = match cost.parts() {
            [part] if let Some(n) = part.evidence() => {
                (("collect", "collects"), format!("evidence {n}"))
            }
            [CostPart::Chosen(CostAction::Tap, chosen)] => {
                (("tap", "taps"), self.untapped_things(*chosen))
            }
            [CostPart::Chosen(CostAction::Sacrifice, chosen)] => {
                (("sacrifice", "sacrifices"), self.sacrificed_things(*chosen))
            }
            [CostPart::Chosen(CostAction::Exile, chosen)] => {
                (("pay", "pays"), self.paid_and_exiled(cost.mana, *chosen))
            }
            _ => (("pay", "pays"), super::super::costs::paid(cost)),
        };
        vec![self.clause(player, verb, |_| what)]
    }

    /// "You may draw a card", or "you may have target player draw a card" where the
    /// instruction's own clause did not take the "may".
    pub(super) fn may(&mut self, player: Players, effect: &Effect) -> Vec<String> {
        self.may = true;
        let mut clauses = self.effect(effect);
        if std::mem::take(&mut self.may) {
            let who = self.player(player);
            prefix(&mut clauses, &format!("{who} may have "));
            // "You may have it become a 0/0 Elemental creature".
            // Only the main verb: a quoted ability keeps its own.
            if matches!(effect, Effect::Modify { .. })
                && let Some(first) = clauses.first_mut()
                && let Some(verb) = first.find(" becomes ")
                && first.find('"').is_none_or(|quote| verb < quote)
            {
                *first = first.replacen(" becomes ", " become ", 1);
            }
        } else if player != Players::You
            && matches!(
                effect,
                Effect::CreateTokens {
                    player: Players::You,
                    ..
                }
            )
            && let Some(first) = clauses.first_mut()
            && let Some(rest) = first.strip_prefix("you may ")
        {
            // Another player chooses whether you do it: "target opponent may have you create
            // two Lander tokens".
            *first = format!("{} may have you {rest}", self.player(player));
        } else if player != Players::You
            && let Some(first) = clauses.first_mut()
            && first.starts_with("you may ")
        {
            // Another player chooses whether an instruction that names no player happens: "that
            // player may put a +1/+1 counter on this creature".
            first.replace_range(.."you".len(), &self.player(player));
        } else if player == Players::You
            && let Some(subject) = super::super::clauses::subject_of(effect)
            && subject != Players::You
        {
            // The clause took the "may" for its own player, who does not choose: "you may have
            // target player discard a card".
            if let Some(first) = clauses.first_mut()
                && let Some((who, rest)) = first.split_once(" may ")
            {
                *first = format!("you may have {who} {rest}");
            }
        }
        clauses
    }
}
