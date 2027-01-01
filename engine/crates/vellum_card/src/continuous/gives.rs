//! What a modification gives the permanent it changes.

use super::{ChosenKind, Modification};
use crate::characteristics::{BasicLandTypes, Subtypes};
use crate::words::Words;

impl Modification {
    /// The subtypes this modification can give a permanent or name in a keyword.
    pub(crate) fn granted_subtypes(&self) -> Option<Subtypes> {
        // "Islandwalk" asks whether a land the defending player controls is an Island
        // (CR 702.14c), so a landwalk names its subtype.
        match *self {
            Modification::AddSubtypeWord(word) | Modification::SetSubtypeWord(word) => {
                Some(Subtypes::of(&[word.read(&Words::NONE)]))
            }
            Modification::SetLandTypeWords(types) => Some(
                types
                    .read(&Words::NONE)
                    .subtypes()
                    .fold(Subtypes::NONE, Subtypes::with),
            ),
            Modification::Chosen {
                kind: ChosenKind::BasicLandType | ChosenKind::SecondBasicLandType,
                ..
            }
            | Modification::AddEveryBasicLandType
            | Modification::AddEveryLandType => Some(
                BasicLandTypes::ALL
                    .subtypes()
                    .fold(Subtypes::NONE, Subtypes::with),
            ),
            Modification::SnowLandwalkOfChosenType
            | Modification::Chosen {
                kind: ChosenKind::LandType,
                ..
            } => Some(
                BasicLandTypes::ALL
                    .subtypes()
                    .chain(crate::phrases::NONBASIC_LANDWALK_TYPES)
                    .fold(Subtypes::NONE, Subtypes::with),
            ),
            Modification::AddKeywords(keywords) => Some(keywords.landwalk()),
            Modification::Control
            | Modification::AddTypes(_)
            | Modification::AddSupertypes(_)
            | Modification::RemoveSupertypes(_)
            | Modification::RemoveSubtype(_)
            | Modification::RemoveTypes(_)
            | Modification::SetTypes(_)
            | Modification::Grant(_)
            | Modification::DefinePt { .. }
            | Modification::ModifyPt(..)
            | Modification::ModifyPtLarge(..)
            | Modification::MultiplyPt { .. }
            | Modification::ModifyPtBy { .. }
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
            | Modification::SetBasePt(..)
            | Modification::SwitchPt
            | Modification::AddProtection(_)
            | Modification::GrantEscape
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
            | Modification::GrantFlashback { .. }
            | Modification::GrantToCards(_)
            | Modification::GrantEncoreForManaValue
            | Modification::SetName(_)
            | Modification::AllNames(_)
            | Modification::ControlBy(_)
            | Modification::ControlledByMonarch
            | Modification::SetBasePower(_)
            | Modification::SetBaseToughness(_)
            | Modification::AddEveryCreatureType
            | Modification::AddEveryNonbasicLandType
            | Modification::CopyCreatureTypesFrom(_)
            | Modification::GrantOthers
            | Modification::CopyEntryChoice
            | Modification::FullTextOfGraveyardTop { .. }
            | Modification::ReadColorWordsAsChosen
            | Modification::Lend(_) => None,
        }
    }

    /// Whether this grants a keyword or increases power or toughness without reducing either.
    pub(crate) fn helps_target(&self) -> bool {
        match *self {
            Modification::AddKeywords(_)
            | Modification::SnowLandwalkOfChosenType
            | Modification::HexproofFromChosenColor
            | Modification::HexproofFromOwnColors
            | Modification::MultiplyPt { .. } => true,
            // An amount is never less than zero (CR 107.1b), so the sign of power decides, as
            // it does for most "+X/-X" pump spells.
            Modification::ModifyPtBy { signs, .. } => !signs.lowers_power(),
            Modification::ModifyPt(power, toughness) => {
                power >= 0 && toughness >= 0 && (power, toughness) != (0, 0)
            }
            Modification::ModifyPtLarge(power, toughness) => power >= 0 && toughness >= 0,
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
            | Modification::Grant(_)
            | Modification::DefinePt { .. }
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
            | Modification::SetBasePt(..)
            | Modification::SwitchPt
            | Modification::AddProtection(_)
            | Modification::ColorOfManaProduced
            | Modification::GrantEscape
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
            | Modification::SetBasePower(_)
            | Modification::SetBaseToughness(_)
            | Modification::AddEveryCreatureType
            | Modification::CopyCreatureTypesFrom(_)
            | Modification::GrantOthers
            | Modification::CopyEntryChoice
            | Modification::FullTextOfGraveyardTop { .. }
            | Modification::ReadColorWordsAsChosen
            | Modification::Lend(_) => false,
        }
    }
}
