//! Visits what a continuous effect holds: whom it affects, its condition and its modifications.

use super::Visit;
use crate::continuous::{LayerSpec, Modification};

impl LayerSpec {
    pub(super) fn walk(&self, visit: Visit) {
        self.affected.walk(visit);
        if let Some(condition) = &self.condition {
            condition.walk(visit);
        }
        for modification in self.modifications {
            modification.walk(visit);
        }
    }
}

impl Modification {
    pub fn walk(&self, visit: Visit) {
        if let Some((power, toughness)) = self.pt_amounts() {
            for amount in [power, toughness].into_iter().flatten() {
                amount.walk(visit);
            }
        }
        if let Modification::AddProtection(protection) = self {
            protection.walk(visit);
        }
    }
}

impl crate::Protection {
    pub fn walk(&self, visit: Visit) {
        match self {
            crate::Protection::From(filter) => filter.walk(visit),
            crate::Protection::ColorsOf(objects)
            | crate::Protection::CardTypesOf(objects)
            | crate::Protection::ManaValuesOf(objects) => {
                objects.walk(visit);
            }
            crate::Protection::Sparing(protection, _) => protection.walk(visit),
            crate::Protection::ColorWords(_)
            | crate::Protection::ChosenColor
            | crate::Protection::ChosenName
            | crate::Protection::SourceChosenColor
            | crate::Protection::OutsideCommanderIdentity
            | crate::Protection::ColorlessOrChosenColor
            | crate::Protection::ArtifactOrChosenColor
            | crate::Protection::PermanentsCastThisTurn => {}
        }
    }
}
