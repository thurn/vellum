//! Collecting evidence as a cost (see CR 701.59a).

use super::{Chosen, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Collect evidence N" ([`Measure::TotalManaValue`], CR 701.59a): exile any number of
    /// cards from the payer's graveyard with total mana value N or greater.
    pub const fn collect_evidence(n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter: Filter::Any,
                other: false,
                measure: Measure::TotalManaValue(n),
            },
        )
    }

    /// "Collect evidence X, where X is the total mana value of the permanents this spell targets"
    /// ([`Measure::TargetsManaValue`]): a spell's additional cost.
    pub const fn collect_evidence_of_targets() -> CostPart {
        CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter: Filter::Any,
                other: false,
                measure: Measure::TargetsManaValue,
            },
        )
    }

    /// Whether it is [`CostPart::collect_evidence_of_targets`].
    pub const fn is_evidence_of_targets(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(
                CostAction::Exile,
                Chosen {
                    measure: Measure::TargetsManaValue,
                    ..
                }
            )
        )
    }

    /// Whether it is collecting evidence ([`CostPart::collect_evidence`]), and of how much.
    pub const fn evidence(&self) -> Option<u8> {
        if let CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                filter: Filter::Any,
                other: false,
                measure: Measure::TotalManaValue(n),
            },
        ) = self
        {
            Some(*n)
        } else {
            None
        }
    }
}
