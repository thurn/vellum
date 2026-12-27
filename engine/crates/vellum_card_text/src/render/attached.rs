//! Wording of an instruction that depends on a permanent being attached, and of the conditions
//! "if you didn't create a token this way" and "if you lost life this way" after an instruction
//! that may do so; and of what an Aura says of its creature under a condition and "otherwise".

use super::Ctx;
use super::conditions::kind_of;
use super::filters::Kind;
use super::words::{keywords, list};
use crate::continuous::{Governed, Modification};
use crate::effect::{Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// What a permanent is attached to: "Aura or Equipment attached to a creature you control" is
    /// attached to one of those creatures, and never to all of them.
    pub(super) fn host(&mut self, objects: Objects) -> String {
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        {
            let kind = Kind::Permanent;
            self.noun(filter, kind).indefinite(kind)
        } else {
            self.objects(objects)
        }
    }

    /// "Enchanted creature gets -4/-0" of an Aura that can also be attached to a permanent that
    /// isn't a creature, such as a Vehicle: only a creature has power and toughness to change,
    /// so the condition that it is one is said as the noun.
    pub(super) fn enchanted_creature_pt(&mut self, layer: &crate::LayerSpec) -> Option<String> {
        let creature = Condition::Is(Objects::AttachedTo, Filter::Types(crate::Types::CREATURE));
        if layer.affected != Objects::AttachedTo
            || layer.condition != Some(creature)
            || !matches!(layer.modifications, [Modification::ModifyPt(..)])
        {
            return None;
        }
        // Auras that can also enchant a noncreature permanent of another kind say "As long as
        // enchanted permanent is a creature" instead.
        let enchants = self.face.and_then(crate::Face::enchant_spec)?.filter;
        let vehicle = Filter::Subtype(crate::Subtype::Vehicle);
        if !matches!(enchants, Filter::AnyOf(any) if any.contains(&vehicle)) {
            return None;
        }
        let host = self.attached_to();
        let text = self.layered(layer);
        let rest = text.strip_prefix(&host)?;
        Some(format!("enchanted creature{rest}"))
    }

    /// Equipment can give a bonus and impose a blocking requirement in one sentence.
    pub(super) fn attached_requirement(
        &mut self,
        abilities: &[crate::Ability],
    ) -> Option<(String, usize)> {
        let [bonus, requirement, ..] = abilities else {
            return None;
        };
        let layer = bonus.layer()?;
        let Governed::RequireBlock {
            attackers: Objects::AttachedTo,
            blockers,
        } = requirement.rule()?.what
        else {
            return None;
        };
        if layer.affected != Objects::AttachedTo
            || layer.condition.is_some()
            || requirement.condition().is_some()
            || !matches!(layer.modifications, [Modification::ModifyPt(..)])
        {
            return None;
        }
        let first = self.layered(layer);
        let blocker = self.one_of(*blockers);
        let sentence = format!("{first} and must be blocked by {blocker} if able");
        Some((super::abilities::sentences(&[sentence]), 2))
    }

    /// What an Aura says of the creature it is attached to under a condition and "otherwise", and
    /// how many of `abilities` that text says.
    pub(super) fn attached_otherwise(
        &mut self,
        abilities: &[crate::Ability],
    ) -> Option<(String, usize)> {
        self.umbra_armor_otherwise(abilities)
            .or_else(|| self.attached_or_otherwise(abilities))
            .or_else(|| self.attached_or_prevent(abilities))
            .or_else(|| self.attached_layered_otherwise(abilities))
            .or_else(|| self.attached_by_turn(abilities))
    }

    /// "Enchanted creature gets +2/+2 as long as it's an enchantment. Otherwise, it gets
    /// -2/-2.": two static abilities modifying the attached object under opposite conditions on
    /// what it is.
    fn attached_layered_otherwise(
        &mut self,
        abilities: &[crate::Ability],
    ) -> Option<(String, usize)> {
        let [while_it_is, otherwise, ..] = abilities else {
            return None;
        };
        let (first, second) = (while_it_is.layer()?, otherwise.layer()?);
        let condition = first.condition?;
        if !matches!(condition, Condition::Is(Objects::AttachedTo, _))
            || first.affected != Objects::AttachedTo
            || second.affected != Objects::AttachedTo
            || !matches!(second.condition, Some(Condition::Not(c)) if *c == condition)
        {
            return None;
        }
        let who = self.objects(Objects::AttachedTo);
        let is = self.condition(condition);
        let is = is.strip_prefix(&who)?.strip_prefix(" is ")?;
        let gets = self.layered(first);
        let other = self.layered(second);
        let other = other.strip_prefix(&who)?;
        Some((
            super::abilities::sentences(&[
                format!("{gets} as long as it's {is}"),
                format!("otherwise, it{other}"),
            ]),
            2,
        ))
    }

    /// "Equipped creature has deathtouch during your turn. Otherwise, it has reach.": two
    /// static abilities that give keywords under opposite conditions on whose turn it is.
    fn attached_by_turn(&mut self, abilities: &[crate::Ability]) -> Option<(String, usize)> {
        let [yours, others, ..] = abilities else {
            return None;
        };
        let (first, second) = (yours.layer()?, others.layer()?);
        let your_turn = Condition::TurnOf(Players::You);
        let ([Modification::AddKeywords(has)], [Modification::AddKeywords(otherwise)]) =
            (first.modifications, second.modifications)
        else {
            return None;
        };
        if first.affected != Objects::AttachedTo
            || second.affected != Objects::AttachedTo
            || first.condition != Some(your_turn)
            || !matches!(second.condition, Some(Condition::Not(c)) if *c == your_turn)
        {
            return None;
        }
        let who = self.objects(Objects::AttachedTo);
        let has = list(&keywords(*has), "and");
        let otherwise = list(&keywords(*otherwise), "and");
        Some((
            super::abilities::sentences(&[
                format!("{who} has {has} during your turn"),
                format!("otherwise, it has {otherwise}"),
            ]),
            2,
        ))
    }

    /// "As long as another player controls enchanted creature, it can't attack or block.
    /// Otherwise, this Aura has umbra armor.": two static abilities under opposite conditions,
    /// a ban on the enchanted creature unless you control it and umbra armor while you do. How
    /// many abilities the text says is the second value.
    fn umbra_armor_otherwise(&mut self, abilities: &[crate::Ability]) -> Option<(String, usize)> {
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

    /// "Enchanted creature gets +2/+2 as long as it's a Detective you control. Otherwise, it has
    /// base power and toughness 1/1 and can't block Detectives.": a static ability under a
    /// condition on the creature, and one more with a rule change under the opposite condition.
    /// How many abilities the text says is the second value.
    fn attached_or_otherwise(&mut self, abilities: &[crate::Ability]) -> Option<(String, usize)> {
        let [while_it_is, otherwise, rule, ..] = abilities else {
            return None;
        };
        let (first, second) = (while_it_is.layer()?, otherwise.layer()?);
        let changed = rule.rule()?;
        let condition = first.condition?;
        let opposite = |other: Option<&Condition>| matches!(other, Some(Condition::Not(c)) if **c == condition);
        if !matches!(condition, Condition::Is(Objects::AttachedTo, _))
            || first.affected != Objects::AttachedTo
            || second.affected != Objects::AttachedTo
            || !opposite(second.condition.as_ref())
            || !opposite(rule.condition())
        {
            return None;
        }
        let who = self.objects(Objects::AttachedTo);
        let is = self.condition(condition);
        let is = is.strip_prefix(&who)?.strip_prefix(" is ")?;
        let gets = self.layered(first);
        let has = self.layered(second);
        let has = has.strip_prefix(&who)?;
        let ruled = self.rule_change(changed);
        let ruled = ruled.strip_prefix(&who)?;
        Some((
            super::abilities::sentences(&[
                format!("{gets} as long as it's {is}"),
                format!("otherwise, it{has} and{ruled}"),
            ]),
            3,
        ))
    }

    /// "Enchanted creature has double strike as long as it's an enchantment. Otherwise, prevent
    /// all damage that would be dealt by enchanted creature.": a static ability under a condition
    /// on the attached creature, and a rule change preventing its damage under the opposite
    /// condition.
    fn attached_or_prevent(&mut self, abilities: &[crate::Ability]) -> Option<(String, usize)> {
        let [while_it_is, otherwise, ..] = abilities else {
            return None;
        };
        let first = while_it_is.layer()?;
        let rule = otherwise.rule()?;
        let condition = first.condition?;
        if !matches!(condition, Condition::Is(Objects::AttachedTo, _))
            || first.affected != Objects::AttachedTo
            || !matches!(rule.what, Governed::PreventDamageBy { .. })
            || rule.when != crate::continuous::When::AsUsual
            || !matches!(otherwise.condition(), Some(Condition::Not(c)) if **c == condition)
        {
            return None;
        }
        let who = self.objects(Objects::AttachedTo);
        let is = self.condition(condition);
        let is = is.strip_prefix(&who)?.strip_prefix(" is ")?;
        let gets = self.layered(first);
        let prevents = self.rule_change(rule);
        Some((
            super::abilities::sentences(&[
                format!("{gets} as long as it's {is}"),
                format!("otherwise, {prevents}"),
            ]),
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
        matches!(
            effect,
            crate::Effect::ExchangeLife { .. } | crate::Effect::ExchangeLifeBetween(_)
        )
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

/// "Attach all Equipment on the battlefield to it", whoever controls them.
pub(super) fn attached_from(objects: Objects) -> &'static str {
    let equipment = Objects::All {
        zone: crate::Zone::Battlefield,
        filter: Filter::Subtype(crate::Subtype::Equipment),
    };
    if objects == equipment {
        " on the battlefield"
    } else {
        ""
    }
}
