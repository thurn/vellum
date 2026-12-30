//! Constants and questions about [`KeywordEffect`] that stand beside its variants.

use super::{DesignationEffect, KeywordEffect};
use crate::effect::{Effect, Objects};
use crate::filter::Filter;

/// "The sector of your choice", as the instruction before the one that acts on its creatures
/// ([`KeywordEffect::ChooseSector`]).
pub const CHOOSE_SECTOR: Effect = Effect::Keyword(&KeywordEffect::ChooseSector);

impl Effect {
    /// The permanents that it turns to their other faces: those it transforms or converts.
    pub const fn turns_over(&self) -> Option<Objects> {
        if let Effect::Transform(objects) | Effect::Keyword(&KeywordEffect::Convert(objects)) =
            *self
        {
            Some(objects)
        } else {
            None
        }
    }
}

impl KeywordEffect {
    /// "An Aura card", which [`KeywordEffect::AuraSwap`] takes from a hand.
    pub const AURA_CARD: Filter = Filter::Subtype(crate::Subtype::Aura);

    /// The instruction itself, out of the family that holds it ([`KeywordEffect::FaceDown`] and the
    /// others), for a reader that names an instruction by its variant: "Suspect", never
    /// "Designation".
    pub fn named(&self) -> &dyn core::fmt::Debug {
        if let KeywordEffect::FaceDown(effect) = self {
            effect
        } else if let KeywordEffect::Combat(effect) = self {
            effect
        } else if let KeywordEffect::NextSpell(effect) = self {
            effect
        } else if let KeywordEffect::Designation(effect) = self {
            effect
        } else {
            self
        }
    }

    /// The layer modifications it starts ([`Effect::modifications`]).
    pub const fn modifications(&self) -> &'static [crate::Modification] {
        if let KeywordEffect::Designation(DesignationEffect::Suspect(_)) = self {
            crate::ability::SUSPECTED
        } else if let KeywordEffect::ModifyAtRandom(by) = self {
            by.choices
        } else {
            &[]
        }
    }
}

// `Effect::Keyword` holds a reference, so adding it left `Effect` at its size. The filter that
// `Tally::EnteredMatching` holds beside the players and the span made it 8 bytes larger, and
// `PutTo::MayEnterMatchingElseHand(&'static Filter)` makes `PutTo` 16 bytes (and the `Found`
// variants holding two `PutTo`s 48 bytes), bringing `Effect` to 224 bytes.
const _: () = assert!(size_of::<Effect>() == 224);
