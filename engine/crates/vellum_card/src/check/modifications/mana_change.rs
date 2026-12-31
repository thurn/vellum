//! What the card table refuses of a change to the mana that abilities produce.

use super::super::{Checked, Malformed, Scope};
use crate::continuous::ManaChange;

impl Scope<'_> {
    /// Checks the filters and amounts that a change to mana reads.
    pub(super) const fn mana_change(self, change: &ManaChange) -> Checked {
        if !change.adds_what_it_asks() {
            return Err(Malformed::ManaChange);
        }
        match change {
            ManaChange::ReplaceIfAtLeast { tapped, .. }
            | ManaChange::ReplaceWithChosen { tapped, .. }
            | ManaChange::ReplaceType { tapped, .. }
            | ManaChange::ChosenColorInstead { tapped }
            | ManaChange::AddsChosenColor { source: tapped }
            | ManaChange::AddsWhenTappedForChosenColor { tapped } => self.filter(tapped),
            ManaChange::MayAddRestricted {
                tapped, instead, ..
            } => match (self.filter(tapped), instead) {
                (Ok(()), Some((filter, _))) => self.filter(filter),
                (checked, _) => checked,
            },
            // Only an instruction has permanents to name.
            ManaChange::ColorlessOf { .. }
            | ManaChange::Adds {
                added: crate::Added::AnyColor(0),
                ..
            } => Err(Malformed::ManaChange),
            ManaChange::Adds {
                added: crate::Added::TypeProducedPerNamesake(filter),
                ..
            } => self.filter(filter),
            ManaChange::Adds {
                added: crate::Added::Counted(_, amount),
                ..
            } => self.amount(amount),
            ManaChange::Adds { .. }
            | ManaChange::Multiplies { .. }
            | ManaChange::ColoredBecomes(_) => Ok(()),
        }
    }
}
