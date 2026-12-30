//! The rule changes that an instruction of a keyword starts.

use super::{DesignationEffect, KeywordEffect, NextSpellEffect};
#[cfg(doc)]
use crate::effect::Effect;
use crate::effect::next_spell::names_chosen_card_type;

impl KeywordEffect {
    /// The rule changes it starts that the game numbers and no ability is said to name, so that
    /// a mode of an ability may start them beside another mode's own ([`Effect::shared_rules`]).
    pub(crate) const fn shared_rules(&self) -> &'static [crate::RuleChange] {
        if let KeywordEffect::Designation(DesignationEffect::Detain(_)) = self {
            &crate::DETAINED
        } else if let KeywordEffect::CombatOnly(_) = self {
            core::slice::from_ref(&crate::ONLY_CHOSEN_ATTACK)
        } else if let KeywordEffect::IgnoreThis = self {
            core::slice::from_ref(&crate::IGNORED)
        } else if let KeywordEffect::MayPayToEnd(rule) = self {
            core::slice::from_ref(rule)
        } else if let KeywordEffect::ExtraTurn(extra) = self {
            core::slice::from_ref(extra.rule)
        } else if let KeywordEffect::NextSpell(effect) = self {
            effect.shared_rules()
        } else {
            &[]
        }
    }

    /// The rule change it starts ([`Effect::started_rule`]).
    pub(crate) const fn started_rule(&self) -> Option<&'static crate::RuleChange> {
        if let KeywordEffect::NextSpell(effect) = self {
            effect.started_rule()
        } else if let KeywordEffect::CantBeCountered(_) = self {
            Some(&crate::CANT_BE_COUNTERED)
        } else if let KeywordEffect::Designation(DesignationEffect::GoadNamedHere) = self {
            Some(&crate::GOADED)
        } else {
            None
        }
    }
}

impl NextSpellEffect {
    /// The rule changes it starts that no ability is said to name
    /// ([`KeywordEffect::shared_rules`]).
    const fn shared_rules(&self) -> &'static [crate::RuleChange] {
        if let NextSpellEffect::NextSpellMayFlash(next) = self {
            core::slice::from_ref(next.flash)
        } else if let NextSpellEffect::NextSpellFree(_, rule) = self
            && names_chosen_card_type(rule)
        {
            &crate::NEXT_SPELL_OF_TYPE_FREE
        } else if let NextSpellEffect::NextSpellFree(_, rule)
        | NextSpellEffect::NextSpellHasStorm(_, rule) = self
        {
            core::slice::from_ref(rule)
        } else if let NextSpellEffect::NextSpellReduction(_) = self {
            core::slice::from_ref(&crate::NEXT_SPELL_REDUCTION)
        } else if let NextSpellEffect::NextSpellLifeCost = self {
            core::slice::from_ref(&crate::NEXT_SPELL_LIFE_COST)
        } else {
            &[]
        }
    }

    /// The rule change it starts ([`KeywordEffect::started_rule`]).
    pub(super) const fn started_rule(&self) -> Option<&'static crate::RuleChange> {
        if let NextSpellEffect::NextSpellCantBeCountered(_)
        | NextSpellEffect::NextSpellMayFlash(crate::effect::NextSpellFlash {
            cant_be_countered: true,
            ..
        }) = self
        {
            Some(&crate::CANT_BE_COUNTERED)
        } else if let NextSpellEffect::NextSpellHas(_, keyword) = self {
            crate::continuous::next_spell_has_rule(*keyword)
        } else if let NextSpellEffect::NextSpellCostsLess(_, less) = self {
            crate::continuous::next_spell_costs_less_rule(*less)
        } else {
            None
        }
    }
}
