//! What an instruction needs before it does anything: something to choose, or mana to pay.

use super::Branches;
use crate::effect::{ChoiceEffect, Condition, Effect, Objects};

impl Effect {
    /// The objects its player must choose one of before it does anything else
    /// ([`Effect::Choose`], not optional): with none of them it does nothing at all, which a
    /// player about to pay for it can be told ([`crate::Ability::needs`]).
    pub const fn needs(&self) -> Option<Objects> {
        // Which options of a choice for each player are done depends on the answers.
        if let Effect::Choice(ChoiceEffect::CollectOptions { .. }) = self {
            return None;
        }
        if let Branches::Sequence([first, ..]) = self.branches() {
            return first.needs();
        }
        match self.choice() {
            Some((among, false, _)) => Some(among),
            Some(_) | None => None,
        }
    }

    /// The mana its controller must pay for it to do anything: "you may pay [cost]. If you do,
    /// [the rest]", with nothing else in it ([`Effect::MayPay`] of mana alone by [`crate::Players::You`],
    /// then only [`Effect::If`] on [`Condition::Did`] with no otherwise). A controller who
    /// can't pay is not asked, and the rest does nothing ([`crate::Ability::rests_on`]).
    pub const fn rests_on(&self) -> Option<crate::ManaCost> {
        if let Effect::Choice(ChoiceEffect::CollectOptions { .. }) = self {
            return None;
        }
        let Branches::Sequence([first, rest @ ..]) = self.branches() else {
            return None;
        };
        let Effect::MayPay {
            player: crate::Players::You,
            cost,
        } = first
        else {
            return None;
        };
        if !cost.parts().is_empty() {
            return None;
        }
        let mut i = 0;
        while i < rest.len() {
            if !matches!(
                rest[i],
                Effect::If {
                    condition: Condition::Did,
                    otherwise: None,
                    ..
                }
            ) {
                return None;
            }
            i += 1;
        }
        Some(cost.mana)
    }
}
