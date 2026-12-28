//! [`AnyNumber`]: what a spell's caster may give up any number of for a lower cost.

use super::CastingOption;
use crate::cost::{Chosen, CostAction, Measure};
use crate::ids::Zone;

/// "As an additional cost to cast this spell, you may [`action`](Self::action) any number of
/// [`filter`](Self::filter). This spell costs {[`less`](Self::less)} less to cast for each":
/// what [`CastingOption::ReducingSacrifice`], [`CastingOption::ReducingExileFromHand`],
/// [`CastingOption::ReducingExileFromGraveyard`] and [`CastingOption::ReducingTap`] have in common, so that the casting steps are one path.
/// [`CastingOption::OptionalSacrificeMany`] takes them too with a `less` of 0: nothing is taken off
/// the cost, and the number given up is what counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnyNumber {
    pub action: CostAction,
    /// Where they are: the battlefield, but for cards to exile.
    pub zone: Zone,
    pub filter: crate::Filter,
    pub less: u8,
}

impl AnyNumber {
    /// The part of a cost that takes `count` of them. The casting steps choose how many, so no
    /// face lists it among its costs.
    pub const fn taking(self, count: u8) -> Chosen {
        Chosen {
            zone: self.zone,
            filter: self.filter,
            other: false,
            measure: Measure::Count(count),
        }
    }
}

impl CastingOption {
    /// What this option lets the caster give up any number of for a lower cost, if it is such an
    /// option.
    pub const fn any_number(self) -> Option<AnyNumber> {
        let (action, zone) = if matches!(self, CastingOption::ReducingExileFromHand { .. }) {
            (CostAction::Exile, Zone::Hand)
        } else if matches!(self, CastingOption::ReducingExileFromGraveyard { .. }) {
            (CostAction::Exile, Zone::Graveyard)
        } else if matches!(self, CastingOption::ReducingTap { .. }) {
            (CostAction::Tap, Zone::Battlefield)
        } else {
            (CostAction::Sacrifice, Zone::Battlefield)
        };
        if let CastingOption::OptionalSacrificeMany { filter } = self {
            return Some(AnyNumber {
                action,
                zone,
                filter,
                less: 0,
            });
        }
        let (CastingOption::ReducingSacrifice { filter, less }
        | CastingOption::ReducingExileFromHand { filter, less }
        | CastingOption::ReducingExileFromGraveyard { filter, less }
        | CastingOption::ReducingTap { filter, less }) = self
        else {
            return None;
        };
        Some(AnyNumber {
            action,
            zone,
            filter,
            less,
        })
    }
}
