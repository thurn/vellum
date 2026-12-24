//! Wording of an instruction that depends on a permanent being attached, and of the conditions
//! "if you didn't create a token this way" and "if you lost life this way" after an instruction
//! that may do so; and of the two halves of an Aura that gains umbra armor "otherwise".

use super::Ctx;
use super::conditions::kind_of;
use super::filters::Kind;
use crate::continuous::Governed;
use crate::effect::{Condition, Objects, Players};
use crate::filter::Filter;

impl Ctx {
    /// "As long as another player controls enchanted creature, it can't attack or block.
    /// Otherwise, this Aura has umbra armor.": two static abilities under opposite conditions,
    /// a ban on the enchanted creature unless you control it and umbra armor while you do. How
    /// many abilities the text says is the second value.
    pub(super) fn umbra_armor_otherwise(
        &mut self,
        abilities: &[crate::Ability],
    ) -> Option<(String, usize)> {
        let [ban, armor, ..] = abilities else {
            return None;
        };
        let (ban_rule, armor_rule) = (ban.rule()?, armor.rule()?);
        let you_control_it = Condition::Is(Objects::AttachedTo, Filter::Whose(&Players::You));
        if !matches!(ban_rule.what, Governed::AttackOrBlock(Objects::AttachedTo))
            || !matches!(armor_rule.what, Governed::UmbraArmor(_))
            || !matches!(ban.condition(), Some(Condition::Not(lifted)) if **lifted == you_control_it)
            || armor.condition() != Some(&you_control_it)
        {
            return None;
        }
        let creature = self.objects(Objects::AttachedTo);
        let banned = self.rule_change(ban_rule).replacen(&creature, "it", 1);
        let keyword = self.rule_change(armor_rule);
        Some((
            format!(
                "As long as another player controls {creature}, {banned}. Otherwise, {} has {keyword}.",
                self.this,
            ),
            2,
        ))
    }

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
