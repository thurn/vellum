//! What a chosen casting option makes of the cast: the kind of cost it paid, the face of a
//! face-down spell, and whether it replaces the mana cost.

use super::CastingOption;
use crate::cost::Cost;
use crate::cost::casting::{CastingKind, CostKeyword};

impl CastingOption {
    /// The kind of cost paid by choosing this option, which an effect may ask about later.
    /// Morph, fuse, prototype, bestow and disturb select a different set of spell
    /// characteristics, which supply the base cost and say what was cast. Nothing asks later
    /// whether emerge, retrace, casualty, conspire, buyback, entwine, aftermath or a cost paid for
    /// flash was paid. A
    /// multikicker cost is a kicker cost ([CR 702.33c]), so "if it was kicked" reads it
    /// ([CR 702.33d]): "If a spell's controller declares the intention to pay any of that
    /// spell's kicker costs, that spell has been 'kicked.'" Squad's cost is no kicker cost, so
    /// a squad spell is not kicked.
    ///
    /// [CR 702.33c]: https://yawgatog.com/resources/magic-rules/#R70233c
    /// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
    pub const fn kind(self) -> Option<CastingKind> {
        Some(match self {
            CastingOption::Kicker { .. } | CastingOption::Multikicker(_) => CastingKind::Kicker,
            CastingOption::Offspring(_) => CastingKind::Offspring,
            CastingOption::Replicate { .. } => CastingKind::Replicate,
            CastingOption::Impending { .. } => CastingKind::Impending,
            CastingOption::Awaken { .. } => CastingKind::Awaken,
            CastingOption::Rewritten { keyword, .. } => return keyword.kind(),
            CastingOption::Evoke { .. } => CastingKind::Evoke,
            CastingOption::Dash(_) => CastingKind::Dash,
            CastingOption::Warp { .. } => CastingKind::Warp,
            CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. } => CastingKind::Alternative,
            CastingOption::Escape { .. } => CastingKind::Escape,
            CastingOption::Mutate { .. } => CastingKind::Mutate,
            CastingOption::Miracle(_) => CastingKind::Miracle,
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. } => {
                CastingKind::Flashback
            }
            CastingOption::Madness(_) | CastingOption::MadnessPaying { .. } => CastingKind::Madness,
            CastingOption::Blitz { .. } => CastingKind::Blitz,
            CastingOption::Foretell(_) => CastingKind::Foretell,
            CastingOption::MoreThanMeetsTheEye(_) => CastingKind::MoreThanMeetsTheEye,
            CastingOption::Bargain => CastingKind::Bargain,
            CastingOption::Gift => CastingKind::Gift,
            CastingOption::Evidence(_) => CastingKind::Evidence,
            CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_) => CastingKind::Teamwork,
            CastingOption::Additional { .. } => CastingKind::Additional,
            CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } => {
                return keyword.kind();
            }
            CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. } => CastingKind::FromGraveyard,
            CastingOption::Reduced { keyword, .. } => return keyword.kind(),
            CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_)
            | CastingOption::DisguiseReduced { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardExiled { .. }
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::StickerKicker(_)
            | CastingOption::Conspire
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Repeated(_)
            | CastingOption::Squad(_)
            | CastingOption::SquadCost(_)
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Assist
            | CastingOption::RemoveCountersForReduction { .. }
            | CastingOption::AdditionalForFlash { .. }
            | CastingOption::FlashUntilCleanup
            | CastingOption::Aftermath => {
                return None;
            }
        })
    }

    /// The cost that turns a permanent cast face down with this option face up, and the face
    /// the spell has: [`crate::FaceIx::DOWN`] for morph and megamorph, and
    /// [`crate::FaceIx::DOWN_WARD`] for disguise, which adds ward {2}. Every reader of a
    /// face-down cast asks this, so the three keywords are one path. The cost is the one printed,
    /// before what [`CastingOption::DisguiseReduced`] takes off it.
    pub const fn face_down_cast(&self) -> Option<(Cost, crate::FaceIx)> {
        match *self {
            CastingOption::Morph(cost) | CastingOption::Megamorph(cost) => {
                Some((cost, crate::FaceIx::DOWN))
            }
            CastingOption::Disguise(cost) | CastingOption::DisguiseReduced { cost, .. } => {
                Some((cost, crate::FaceIx::DOWN_WARD))
            }
            CastingOption::Gift
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Assist
            | CastingOption::RemoveCountersForReduction { .. }
            | CastingOption::Kicker { .. }
            | CastingOption::Offspring(_)
            | CastingOption::StickerKicker(_)
            | CastingOption::Impending { .. }
            | CastingOption::Awaken { .. }
            | CastingOption::Rewritten { .. }
            | CastingOption::Evoke { .. }
            | CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. }
            | CastingOption::Escape { .. }
            | CastingOption::Mutate { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Dash(_)
            | CastingOption::Warp { .. }
            | CastingOption::Miracle(_)
            | CastingOption::Flashback { .. }
            | CastingOption::FlashbackMinX { .. }
            | CastingOption::Replicate { .. }
            | CastingOption::Madness(_)
            | CastingOption::MadnessPaying { .. }
            | CastingOption::Foretell(_)
            | CastingOption::Blitz { .. }
            | CastingOption::Reduced { .. }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_)
            | CastingOption::MoreThanMeetsTheEye(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardExiled { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. }
            | CastingOption::Bargain
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::Conspire
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Multikicker(_)
            | CastingOption::Keyed { .. }
            | CastingOption::KeyedParts { .. }
            | CastingOption::Repeated(_)
            | CastingOption::Squad(_)
            | CastingOption::SquadCost(_)
            | CastingOption::Evidence(_)
            | CastingOption::Teamwork(_)
            | CastingOption::TeamworkFlash(_)
            | CastingOption::Additional { .. }
            | CastingOption::AdditionalForFlash { .. }
            | CastingOption::FlashUntilCleanup
            | CastingOption::Aftermath => None,
        }
    }

    /// Whether it is paid rather than the mana cost
    /// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)) instead of on top of
    /// it.
    #[inline]
    pub fn is_alternative(self) -> bool {
        matches!(
            self,
            CastingOption::Impending { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Evoke { .. }
                | CastingOption::Dash(_)
                | CastingOption::Warp { .. }
                | CastingOption::Alternative { .. }
                | CastingOption::AlternativeAsInstant { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Escape { .. }
                | CastingOption::Mutate { .. }
                | CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_)
                | CastingOption::DisguiseReduced { .. }
                | CastingOption::Miracle(_)
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Madness(_)
                | CastingOption::MadnessPaying { .. }
                | CastingOption::Foretell(_)
                | CastingOption::Blitz { .. }
                | CastingOption::Bestow { .. }
                | CastingOption::Disturb(_)
                | CastingOption::MoreThanMeetsTheEye(_)
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
        ) || matches!(self, CastingOption::Reduced { keyword, .. } if keyword.alternative())
            || self.cost_keyword().is_some_and(CostKeyword::alternative)
    }
}
