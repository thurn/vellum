//! Instructions about a payment or a permission that Oracle text words as whole sentences:
//! "Then if any player pays {2}, discard three cards.", "... unless that permanent's controller
//! or that player pays {2}. If they do, ...", and "... if you haven't cast the card, return it".

use super::super::{Ctx, words};
use crate::cost::Cost;
use crate::effect::{Condition, Effect, Objects, Players};
use crate::{Behavior, CastTerms, Duration, TriggerEvent, TurnStep};

impl Ctx {
    /// A shape of this module that `effects` end with, after the instructions before it.
    pub(super) fn payment_sentences(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.done_if_any_pays(effects)
            .or_else(|| self.more_if_the_damaged_pays(effects))
            .or_else(|| self.cast_or_returned(effects))
    }

    /// "Draw three cards. Then if any player pays {2}, discard three cards.": a payment offered
    /// for nothing else, and what follows only if somebody made it
    /// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "Some spells,
    /// activated abilities, and triggered abilities read, '[Do something]. If [a player]
    /// [does, doesn't, or can't], [effect].'"
    fn done_if_any_pays(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            before @ ..,
            Effect::UnlessAny {
                effect: Effect::Sequence([]),
                players,
                cost,
            },
            Effect::If {
                condition: Condition::Did,
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let who = match players {
            Players::EachPlayer => "any player",
            Players::EachOpponent => "any opponent",
            _ => return None,
        };
        let mana = mana_only(*cost)?;
        let mut clauses = self.sequence(before);
        let then_word = if clauses.is_empty() { "" } else { "then " };
        let mut done = self.effect(then);
        let first = done.first_mut()?;
        *first = format!("{then_word}if {who} pays {mana}, {first}");
        clauses.extend(done);
        Some(clauses)
    }

    /// "This deals 4 damage to any target unless that permanent's controller or that player
    /// pays {2}. If they do, this deals 2 damage to the permanent or player."
    fn more_if_the_damaged_pays(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Unless {
                effect: damage @ Effect::DealDamage { .. },
                player: Players::TargetOrController(_),
                cost,
            },
            Effect::If {
                condition: Condition::Did,
                then: instead @ Effect::DealDamage { .. },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mana = mana_only(*cost)?;
        let mentioned = self.mentioned.clone();
        let mut clauses = self.effect(damage);
        let first = clauses.last_mut()?;
        if !first.ends_with(" to any target") {
            self.mentioned = mentioned;
            return None;
        }
        first.push_str(" unless that permanent's controller or that player pays ");
        first.push_str(&mana);
        let mut paid = self.effect(instead);
        let paid_first = paid.first_mut()?;
        let dealt = paid_first.strip_suffix(" to it")?;
        *paid_first = format!("if they do, {dealt} to the permanent or player");
        clauses.extend(paid);
        Some(clauses)
    }

    /// "You may cast that card for as long as it remains exiled. At the beginning of the next
    /// end step, if you haven't cast the card, return it to its owner's hand." A card that was
    /// cast is a new object
    /// ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)): "An object that moves
    /// from one zone to another becomes a new object with no memory of, or relation to, its
    /// previous existence." So the return leaves it alone with no condition to say.
    fn cast_or_returned(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            before @ ..,
            Effect::PermitCast {
                player: Players::You,
                cards: Objects::Those,
                duration: Duration::Indefinite,
                terms,
            },
            Effect::Delay {
                ability,
                object: Some(Objects::Those),
                ..
            },
        ] = effects
        else {
            return None;
        };
        let delayed = self.face?.abilities.get(ability.index())?;
        let trigger = delayed.trigger()?;
        let returns = matches!(
            delayed.body(),
            Behavior::Data(&Effect::ReturnToHand(Objects::Carried))
        );
        if *terms != CastTerms::PLAIN
            || trigger.event != TriggerEvent::Step(TurnStep::End)
            || !returns
        {
            return None;
        }
        let mut clauses = self.sequence(before);
        clauses.push("you may cast that card for as long as it remains exiled".to_owned());
        clauses.push(
            "at the beginning of the next end step, if you haven't cast the card, return it to \
             its owner's hand"
                .to_owned(),
        );
        Some(clauses)
    }
}

/// The mana of a cost that asks for nothing else, as words.
fn mana_only(cost: Cost) -> Option<String> {
    (cost.parts().is_empty()).then(|| words::mana_text(cost.mana))
}
