//! Damage that can't be prevented: "it deals 10 damage to that permanent or player and the damage
//! can't be prevented", and the prohibition "damage can't be prevented".

use super::Ctx;
use super::filters::Kind;
use super::prevention::{asks_for_creatures, damage_kind};
use crate::ability::Behavior;
use crate::continuous::Governed;
use crate::effect::{Amount, Condition, Effect, Objects, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "It deals 10 damage to that permanent or player and the damage can't be prevented."
    pub(super) fn deal_unpreventable_damage(
        &mut self,
        to: Recipients,
        amount: Amount,
    ) -> Vec<String> {
        let mut clauses = self.deal_damage(to, amount);
        if let Some(last) = clauses.last_mut() {
            // The instruction before named "any target", which may be a player. The marks around
            // what names an object ([`Ctx::naming`]) are no ASCII characters.
            if let Some((_, to)) = last.rsplit_once(" damage to ")
                && to.chars().filter(char::is_ascii).eq("it".chars())
            {
                last.truncate(last.len() - to.len());
                last.push_str("that permanent or player");
            }
            last.push_str(" and the damage can't be prevented");
        }
        clauses
    }

    /// "Lava Burst deals X damage to any target. If Lava Burst would deal damage to a creature,
    /// that damage can't be prevented or dealt instead to another permanent or player."
    pub(super) fn deal_unstoppable_damage(
        &mut self,
        to: Recipients,
        amount: Amount,
    ) -> Vec<String> {
        let mut clauses = self.deal_damage(to, amount);
        let this = self.this.clone();
        clauses.push(format!(
            "if {this} would deal damage to a creature, that damage can't be prevented or dealt \
             instead to another permanent or player"
        ));
        clauses
    }

    /// Damage that a condition makes unpreventable, where a later ability of the face keeps the
    /// spell from being countered under the same condition: that ability's paragraph says both,
    /// so the instruction here is only the damage.
    pub(super) fn unpreventable_by_rider(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let &Effect::DealDamageUnpreventable { to, amount } = then else {
            return None;
        };
        let dealt = otherwise?;
        let same =
            matches!(*dealt, Effect::DealDamage { to: t, amount: a } if t == to && a == amount);
        // Only the ability right after the damage is merged into its paragraph.
        let said_later = self.face?.abilities.windows(2).any(|pair| {
            matches!(pair[0].body(), Behavior::Data(first) if unpreventable_under(first, &condition))
                && pair[1].condition() == Some(&condition)
                && (pair[1].rule())
                    .is_some_and(|rule| matches!(rule.what, Governed::Counter(Objects::This)))
        });
        (same && said_later).then(|| self.effect(dealt))
    }

    /// A prohibition may apply to every source or only the ones the rule names.
    pub(super) fn unpreventable(&mut self, combat_only: bool, source: Option<Filter>) -> String {
        let damage = damage_kind(combat_only.then_some(true));
        let by = source.map_or_else(String::new, |filter| {
            format!(" that would be dealt by {}", self.damage_sources(filter))
        });
        format!("{damage}{by} can't be prevented")
    }

    /// "By creatures" and "by artifact creatures", but "by artifact sources", and "by this
    /// creature" where the filter names the objects themselves.
    pub(super) fn damage_sources(&mut self, source: Filter) -> String {
        if let Filter::OneOf(objects) = source {
            return self.objects(*objects);
        }
        // "Dealt to this creature by spells that target it": "it" is the permanent with the
        // ability, which the sentence has just named.
        if let Filter::All(
            [
                Filter::InZone(Zone::Stack),
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::This),
                    only: false,
                },
            ],
        ) = source
        {
            return "spells that target it".to_owned();
        }
        let kind = if asks_for_creatures(source) {
            Kind::Permanent
        } else {
            Kind::Source
        };
        self.noun(source, kind).plural(kind)
    }

    /// "Black and/or red permanents and spells are colorless sources of damage"
    /// ([`Governed::DamageSourceIsColorless`]).
    pub(super) fn colorless_sources_of_damage(&mut self, sources: Filter) -> String {
        let kind = Kind::Permanent;
        let which = self
            .noun(sources, kind)
            .plural(kind)
            .replace(" or ", " and/or ");
        format!("{which} and spells are colorless sources of damage")
    }
}

/// Whether `effect`, or the first instruction of its sequence, deals the same damage either way,
/// unpreventably when `condition` holds.
pub(super) fn unpreventable_under(effect: &Effect, condition: &Condition) -> bool {
    let effect = match effect {
        Effect::Sequence([first, ..]) => first,
        other => other,
    };
    matches!(
        *effect,
        Effect::If {
            condition: checked,
            then: &Effect::DealDamageUnpreventable { to, amount },
            otherwise: Some(&Effect::DealDamage { to: t, amount: a }),
        } if checked == *condition && t == to && a == amount
    )
}
