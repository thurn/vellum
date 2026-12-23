//! Wording of an instruction that depends on a permanent being attached, and of the conditions
//! "if you didn't create a token this way" and "if you lost life this way" after an instruction
//! that may do so.

use super::Ctx;
use super::conditions::kind_of;
use super::filters::Kind;
use crate::filter::Filter;

impl Ctx {
    /// An instruction that says "you may pay [cost]" and is done only "if this permanent is
    /// attached to a creature you control", as Springheart Nantuko's landfall ability says. The
    /// condition follows the payment, and later text calls the creature "that creature".
    pub(super) fn may_pay_if_attached(
        &mut self,
        filter: Filter,
        then: &crate::Effect,
    ) -> Option<Vec<String>> {
        let crate::Effect::Sequence([crate::Effect::MayPay { .. }, ..]) = then else {
            return None;
        };
        let noun = self.noun(filter, Kind::Permanent);
        let attached = noun.indefinite(Kind::Permanent);
        let head = self.noun(kind_of(filter), Kind::Permanent);
        let head = head.singular(Kind::Permanent);
        let saved = self.attached_said.replace(head);
        let mut clauses = self.effect(then);
        self.attached_said = saved;
        let first = clauses.first_mut()?;
        *first = format!("{first} if {} is attached to {attached}", self.this);
        Some(clauses)
    }

    /// Whether an instruction, or one it may do, creates a token: what "if you didn't create a
    /// token this way" after it asks about.
    pub(super) fn creates_tokens(effect: &crate::Effect) -> bool {
        if let crate::Effect::Sequence(effects) = effect {
            return effects.iter().any(Ctx::creates_tokens);
        }
        if let crate::Effect::If { then, .. } = effect {
            return Ctx::creates_tokens(then);
        }
        matches!(
            effect,
            crate::Effect::CreateCopies { .. } | crate::Effect::CreateTokens { .. }
        )
    }

    /// Whether an instruction, or one it may do, exchanges life totals: what "if you lost life
    /// this way" after it asks about.
    pub(super) fn exchanges_life(effect: &crate::Effect) -> bool {
        if let crate::Effect::May { effect, .. } = effect {
            return Ctx::exchanges_life(effect);
        }
        matches!(effect, crate::Effect::ExchangeLife { .. })
    }

    /// The instruction after "if you lost life this way, ".
    pub(super) fn if_life_lost(&mut self, then: &crate::Effect) -> Vec<String> {
        let mut clauses = self.effect(then);
        super::clauses::prefix(&mut clauses, "if you lost life this way, ");
        clauses
    }

    /// The instruction after "if you didn't create a token this way, ".
    pub(super) fn unless_token_created(&mut self, then: &crate::Effect) -> Vec<String> {
        let mut clauses = self.effect(then);
        super::clauses::prefix(&mut clauses, "if you didn't create a token this way, ");
        clauses
    }
}
