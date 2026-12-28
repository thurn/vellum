//! What an effect may give cards in exile ([`crate::KeywordEffect::GainInExile`]).

use super::Scope;
use super::{Checked, Malformed};
use crate::ZoneSet;
use crate::effect::CardGrant;
use crate::trigger::TriggerEvent;

impl Scope<'_> {
    /// Whether the ability is one that a card has only while it is in exile.
    pub(super) const fn works_in_exile_alone(self) -> bool {
        let zones = self.ability.zones();
        ZoneSet::EXILE.includes(zones) && !zones.is_empty()
    }

    /// Whether the ability given to cards in exile is one of the face's grants and a kind that the
    /// rules find there: an activated ability that works in exile alone, or a triggered ability that
    /// does, on a step, on a permanent a filter describes entering or on the last counter of a kind
    /// leaving its card.
    pub(super) const fn gained_in_exile(self, given: &CardGrant) -> Checked {
        let (grants, grant) = (self.face.grants, given.grant.index());
        if grant < grants.len() && works_in_exile(&grants[grant]) {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "an ability gained in exile that is neither activated there nor a trigger there on a step, an entry or a last counter",
            ))
        }
    }
    /// Whether the ability given to spells on the stack is one of the face's grants and a static
    /// replacement ability that modifies how the entering permanent enters the battlefield
    /// ([`crate::KeywordEffect::GrantSpellAbility`]).
    pub(super) const fn gained_by_spell(self, given: &CardGrant) -> Checked {
        let (grants, grant) = (self.face.grants, given.grant.index());
        if grant < grants.len() && is_spell_entry_grant(&grants[grant]) {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "an ability granted to a spell that is neither sunburst nor an entering replacement with fixed counters",
            ))
        }
    }
}

const fn is_spell_entry_grant(ability: &crate::Ability) -> bool {
    let Some(replacement) = ability.replacement() else {
        return false;
    };
    matches!(replacement.replaces, crate::Replaced::ThisEnters)
        && matches!(
            replacement.rewrite,
            crate::Rewrite::EntersWithCounters(_, crate::Amount::Fixed(_))
                | crate::Rewrite::Sunburst
        )
}

const fn works_in_exile(ability: &crate::Ability) -> bool {
    if matches!(ability.kind(), crate::AbilityKind::Activated) {
        return ZoneSet::EXILE.includes(ability.zones()) && !ability.zones().is_empty();
    }
    let Some(trigger) = ability.trigger() else {
        return false;
    };
    ZoneSet::EXILE.includes(ability.zones())
        && !ability.zones().is_empty()
        && !trigger.delayed
        // The card is in exile, so what enters is another object.
        && (matches!(
            trigger.event,
            TriggerEvent::Step(_) | TriggerEvent::LastCounterRemoved(_)
        ) || matches!(trigger.event, TriggerEvent::Enters)
            && !trigger.batched
            && matches!(trigger.subject, crate::Subject::A(_)))
}
