//! The amounts a [`Modification`] of power and toughness reads, and the loss of protection from
//! colors.

use super::Modification;
use crate::characteristics::Colors;
use crate::effect::Amount;
use crate::words::ColorWords;

impl Modification {
    /// "Loses protection from [colors]" ([`Modification::LoseProtectionFrom`]), as Cephalid Snitch
    /// says of black. Each permanent keeps every other protection it has, the other colors of
    /// "protection from all colors" among them ([CR 702.16g]): "“Protection from [quality A] and
    /// from [quality B]” is shorthand for “protection from [quality A]” and “protection from
    /// [quality B]”; it behaves as two separate protection abilities." Protection from another
    /// quality that such a source has, as from creatures or from everything, stays too. Protection
    /// gained with a later timestamp stays (see CR 613.7).
    ///
    /// [CR 702.16g]: https://yawgatog.com/resources/magic-rules/#R70216g
    #[must_use]
    pub const fn lose_protection_from(colors: Colors) -> Modification {
        Modification::LoseProtectionFrom(ColorWords::new(colors))
    }

    /// The power and toughness amounts of a modification that reads amounts: a definition
    /// gives one or both, a base power and toughness or a change by amounts both.
    pub const fn pt_amounts(self) -> Option<(Option<&'static Amount>, Option<&'static Amount>)> {
        match self {
            Modification::DefinePt { power, toughness } => Some((power, toughness)),
            Modification::SetBasePt(power, toughness)
            | Modification::ModifyPtBy {
                power, toughness, ..
            } => Some((Some(power), Some(toughness))),
            Modification::SetBasePower(power) => Some((Some(power), None)),
            Modification::SetBaseToughness(toughness) => Some((None, Some(toughness))),
            Modification::Control
            | Modification::AddTypes(_)
            | Modification::AddSupertypes(_)
            | Modification::RemoveSupertypes(_)
            | Modification::RemoveSubtype(_)
            | Modification::RemoveTypes(_)
            | Modification::SetTypes(_)
            | Modification::AddSubtypeWord(_)
            | Modification::SetSubtypeWord(_)
            | Modification::SetLandTypeWords(_)
            | Modification::AddKeywords(_)
            | Modification::Grant(_)
            | Modification::ModifyPt(..)
            | Modification::ModifyPtLarge(..)
            | Modification::MultiplyPt { .. }
            | Modification::LoseAllAbilities
            | Modification::LoseNonManaAbilities
            | Modification::LoseCreatureTypes
            | Modification::LoseLandTypes
            | Modification::LoseAbility(_)
            | Modification::LoseThisAbility
            | Modification::LoseKeywords(_)
            | Modification::LoseProtectionFrom(_)
            | Modification::LoseProtection
            | Modification::LoseBandsWithOther
            | Modification::LoseWard
            | Modification::LoseLandwalk
            | Modification::CantHaveKeywords(_)
            | Modification::SetColorWords(_)
            | Modification::AddColorWords(_)
            | Modification::Chosen { .. }
            | Modification::SwitchPt
            | Modification::AddProtection(_)
            | Modification::GrantEscape
            | Modification::SnowLandwalkOfChosenType
            | Modification::HexproofFromChosenColor
            | Modification::ColorOfManaProduced
            | Modification::HexproofFromOwnColors
            | Modification::GrantRetrace
            | Modification::GrantJumpStart
            | Modification::GrantEscapeFor(_)
            | Modification::GrantEscapeAt { .. }
            | Modification::GrantBeamMeUp { .. }
            | Modification::GrantMiracle(_)
            | Modification::GrantMiracleReduced(_)
            | Modification::BorrowKeywords { .. }
            | Modification::BorrowProtection(_)
            | Modification::BorrowColorProtection(_)
            | Modification::StickerAbilities(_)
            | Modification::GrantDredge(_)
            | Modification::GrantMayhem
            | Modification::AddEveryBasicLandType
            | Modification::AddEveryNonbasicLandType
            | Modification::AddEveryLandType
            | Modification::GrantFlashback { .. }
            | Modification::GrantToCards(_)
            | Modification::GrantEncoreForManaValue
            | Modification::SetName(_)
            | Modification::AllNames(_)
            | Modification::ControlBy(_)
            | Modification::ControlledByMonarch
            | Modification::AddEveryCreatureType
            | Modification::CopyCreatureTypesFrom(_)
            | Modification::GrantOthers
            | Modification::CopyEntryChoice
            | Modification::FullTextOfGraveyardTop { .. }
            | Modification::ReadColorWordsAsChosen
            | Modification::Lend(_) => None,
        }
    }
}
