//! Whether a continuous effect's changes to an object's characteristics help or harm it.

use super::{ToneAcc, pt_tone};
use crate::Keywords;
use crate::continuous::{Modification, PtSigns};
use crate::target::TargetTone;

pub(super) fn modifications_tone(modifications: &[Modification]) -> ToneAcc {
    let mut acc = ToneAcc::None;
    for m in modifications {
        let tone = match *m {
            Modification::ModifyPt(p, t) => pt_tone(p.into(), t.into()),
            Modification::ModifyPtLarge(p, t) => pt_tone(p, t),
            Modification::ModifyPtBy { signs, .. } => match signs {
                PtSigns::Plus => ToneAcc::One(TargetTone::Beneficial),
                PtSigns::Minus => ToneAcc::One(TargetTone::Harmful),
                PtSigns::PlusMinus | PtSigns::MinusPlus => ToneAcc::None,
            },
            Modification::AddKeywords(kw) => match kw {
                Keywords::NONE => ToneAcc::None,
                Keywords::DEFENDER => ToneAcc::One(TargetTone::Harmful),
                _ => ToneAcc::One(TargetTone::Beneficial),
            },
            Modification::AddProtection(_)
            | Modification::Grant(_)
            | Modification::GrantOthers
            | Modification::MultiplyPt { .. } => ToneAcc::One(TargetTone::Beneficial),
            Modification::Control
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
            | Modification::CantHaveKeywords(_) => ToneAcc::One(TargetTone::Harmful),
            Modification::AddTypes(_)
            | Modification::RemoveSubtype(_)
            | Modification::RemoveTypes(_)
            | Modification::SetTypes(_)
            | Modification::AddSubtypeWord(_)
            | Modification::SetSubtypeWord(_)
            | Modification::SetLandTypeWords(_)
            | Modification::DefinePt { .. }
            | Modification::SetColorWords(_)
            | Modification::AddColorWords(_)
            | Modification::Chosen { .. }
            | Modification::SetBasePt(_, _)
            | Modification::SwitchPt
            | Modification::GrantEscape
            | Modification::SnowLandwalkOfChosenType
            | Modification::HexproofFromChosenColor
            | Modification::ColorOfManaProduced
            | Modification::HexproofFromOwnColors
            | Modification::Lend(_)
            | Modification::BorrowKeywords { .. }
            | Modification::BorrowProtection(_)
            | Modification::BorrowColorProtection(_)
            | Modification::StickerAbilities(_)
            | Modification::AddEveryBasicLandType
            | Modification::AddEveryNonbasicLandType
            | Modification::AddEveryLandType
            | Modification::AddEveryCreatureType
            | Modification::CopyCreatureTypesFrom(_)
            | Modification::GrantRetrace
            | Modification::GrantJumpStart
            | Modification::GrantEscapeFor(_)
            | Modification::GrantEscapeAt { .. }
            | Modification::GrantBeamMeUp { .. }
            | Modification::GrantMiracle(_)
            | Modification::GrantMiracleReduced(_)
            | Modification::GrantDredge(_)
            | Modification::GrantMayhem
            | Modification::GrantFlashback { .. }
            | Modification::GrantToCards(_)
            | Modification::GrantEncoreForManaValue
            | Modification::SetName(_)
            | Modification::AllNames(_)
            | Modification::CopyEntryChoice
            | Modification::FullTextOfGraveyardTop { .. }
            | Modification::ReadColorWordsAsChosen
            | Modification::ControlBy(_)
            | Modification::ControlledByMonarch
            | Modification::SetBasePower(_)
            | Modification::SetBaseToughness(_)
            | Modification::AddSupertypes(_)
            | Modification::RemoveSupertypes(_) => ToneAcc::None,
        };
        acc = acc.merge(tone);
    }
    acc
}
