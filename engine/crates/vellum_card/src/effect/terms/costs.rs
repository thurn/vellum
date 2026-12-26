//! Terms of a cast that say what it costs: more, whatever the spell targets or unless it targets
//! something, or something else than its mana cost.

use super::CastTerms;
use crate::CounterKind;
use crate::continuous::{Governed, RuleChange, SpellCost};

/// The change to what spells cost that takes off a permission's increase
/// ([`CastTerms::costs_more_unless`]). It is the one written at its address, as every rule change
/// is, so two are the same only if they are one.
#[derive(Clone, Copy, Debug)]
pub struct Lowers(&'static RuleChange);

impl PartialEq for Lowers {
    fn eq(&self, other: &Lowers) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Lowers {}

impl std::hash::Hash for Lowers {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        std::ptr::hash(self.0, h);
    }
}

impl CastTerms {
    /// The rule change that takes off [`CastTerms::costs_more`] for some spells, if one does.
    #[must_use]
    pub const fn lowered_by(&self) -> Option<&'static RuleChange> {
        if let Some(Lowers(rule)) = self.costs_more_unless {
            Some(rule)
        } else {
            None
        }
    }

    /// These terms, with "by waterbending {X} rather than paying its mana cost, where X is its
    /// mana value" (CR 701.67a).
    #[must_use]
    pub const fn waterbending_mana_value(self) -> CastTerms {
        CastTerms {
            waterbends_mana_value: true,
            ..self
        }
    }

    /// These terms, with "by paying an amount of [`kind` counters] equal to its mana value rather
    /// than paying its mana cost".
    #[must_use]
    pub const fn paying_counters_for_mana_value(self, kind: CounterKind) -> CastTerms {
        CastTerms {
            counters_for_mana_value: Some(kind),
            ..self
        }
    }

    /// These terms, with "a spell cast this way costs {`generic`} more to cast".
    #[must_use]
    pub const fn costing_more(self, generic: u8) -> CastTerms {
        CastTerms {
            costs_more: generic,
            ..self
        }
    }

    /// These terms, with "it costs {`generic`} less to cast this way" ([CR 601.2f]): "The total
    /// cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all
    /// additional costs and cost increases, and minus all cost reductions." It takes off generic
    /// mana alone. Said only of a cast offered as an effect resolves ([`crate::Effect::MayCast`]).
    /// The rules carry it out as the reduction of the caster's next spell that
    /// [`crate::NEXT_SPELL_COSTS_LESS`] holds for `generic`, which runs from 1 to 5, and end it with
    /// the offer. Uvilda, Dean of Perfection.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    #[must_use]
    pub const fn costing_less(self, generic: u8) -> CastTerms {
        assert!(
            crate::continuous::next_spell_costs_less_rule(generic).is_some(),
            "a cast costs 1 to 5 less"
        );
        CastTerms {
            costs_less: generic,
            ..self
        }
    }

    /// The rule change that lowers the cost of a spell cast on these terms, if they lower it
    /// ([`CastTerms::costs_less`]).
    #[must_use]
    pub const fn reduction(&self) -> Option<&'static RuleChange> {
        crate::continuous::next_spell_costs_less_rule(self.costs_less)
    }

    /// These terms, with "if that spell doesn't target [something], it costs {`generic`} more to
    /// cast this way". `lowers` takes as much off for a spell that does
    /// ([`CastTerms::costs_more_unless`]).
    #[must_use]
    pub const fn costing_more_unless(self, generic: u8, lowers: &'static RuleChange) -> CastTerms {
        assert!(
            matches!(lowers.what, Governed::SpellCosts { change: SpellCost::Less(n), nth: None, .. }
                if n == generic),
            "what takes the increase off takes off as much"
        );
        CastTerms {
            costs_more: generic,
            costs_more_unless: Some(Lowers(lowers)),
            ..self
        }
    }
}
