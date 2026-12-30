//! The reductions an activated ability makes to its own cost.

use super::{ActivationReduction, OfKind};
use crate::ability::{AIMED_REDUCTION, Ability, AbilityKind};
use crate::effect::Amount;
use crate::filter::Filter;

impl Ability {
    /// "This ability costs {4}{B} less to activate if [condition]": the mana, symbols and all,
    /// that `reduction` takes off this activation's cost while its condition holds as the
    /// activation begins. A symbol the cost has none of takes generic mana ([CR 118.7b]): "If a
    /// cost is reduced by an amount of colored or colorless mana, but the cost doesn't require
    /// mana of that type, the cost is reduced by that amount of generic mana."
    ///
    /// [CR 118.7b]: https://yawgatog.com/resources/magic-rules/#R1187b
    #[must_use]
    pub const fn costs_less_mana_if(self, reduction: &'static ActivationReduction) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated)
                && matches!(self.of_kind, OfKind::None | OfKind::CostLessIf(_)),
            "an activated ability that uses no other kind-specific data"
        );
        Ability {
            of_kind: OfKind::CostLessIf(reduction),
            ..self
        }
    }

    /// The mana its cost is reduced by on a condition ([`Ability::costs_less_mana_if`]).
    #[inline]
    pub const fn mana_reduction(&self) -> Option<&'static ActivationReduction> {
        if let OfKind::CostLessIf(reduction) = self.of_kind {
            Some(reduction)
        } else {
            None
        }
    }

    /// "This ability costs {1} less to activate if it targets a creature with power 3 or
    /// less": `generic` mana less if one of its targets is a permanent that `filter` accepts.
    /// The targets are chosen before the total cost is found
    /// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)): "The player determines
    /// the total cost of the spell."
    #[must_use]
    pub const fn costs_less_if_targets(self, generic: u8, filter: &'static Filter) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated) && matches!(self.of_kind, OfKind::None),
            "an activated ability that uses no other kind-specific data"
        );
        let ability = Ability {
            of_kind: OfKind::CostLessIfTarget(generic, filter),
            ..self
        };
        ability.flagged(AIMED_REDUCTION, true)
    }

    /// The generic mana and the filter of [`Ability::costs_less_if_targets`].
    #[inline]
    pub const fn target_reduction(&self) -> Option<(u8, &'static Filter)> {
        if let OfKind::CostLessIfTarget(generic, filter) = self.of_kind {
            Some((generic, filter))
        } else {
            None
        }
    }

    /// Reduces the generic mana in this activation's cost by the given amount.
    #[must_use]
    pub const fn costs_less_by(self, amount: &'static Amount) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Activated));
        let of_kind = if self.is_channel() {
            OfKind::Channel(Some(amount))
        } else {
            assert!(
                matches!(self.of_kind, OfKind::None | OfKind::CostLessBy(_)),
                "this ability already uses its kind-specific data"
            );
            OfKind::CostLessBy(amount)
        };
        // Settled as the definition compiles: the engine asks at every priority.
        let aimed = amount.needs_a_resolution();
        Ability { of_kind, ..self }.flagged(AIMED_REDUCTION, aimed)
    }

    /// The amount of generic mana this activation's cost is reduced by.
    pub const fn cost_reduction(&self) -> Option<&'static Amount> {
        match self.of_kind {
            OfKind::CostLessBy(amount) => Some(amount),
            OfKind::Channel(amount) => amount,
            OfKind::None
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::CastSelfFrom(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Undaunted
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::Companion(_)
            | OfKind::CompanionRule(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::DeckColors(_)
            | OfKind::Reconfigure
            | OfKind::OpeningHand(_)
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::KeepsCounters(_)
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..) => None,
        }
    }
}
