//! Builders for [`Modification`] values as card files write them.

use super::{Modification, PtSigns};
use crate::characteristics::{BasicLandTypes, Colors, Subtype};
use crate::effect::Amount;
use crate::index::{AbilityIx, GrantIx};
use crate::words::{ColorWords, LandTypeWords, SubtypeWord};

impl Modification {
    /// "Gets +X/+Y" by amounts: [`Modification::ModifyPtBy`] with [`PtSigns::Plus`], as
    /// Craterhoof Behemoth's "+X/+X, where X is the number of creatures you control".
    pub const fn plus_pt_by(power: &'static Amount, toughness: &'static Amount) -> Modification {
        Modification::pt_by(power, toughness, PtSigns::Plus)
    }

    /// "Gets -X/-Y" by amounts: [`Modification::ModifyPtBy`] with [`PtSigns::Minus`], as
    /// Death Wind's "-X/-X".
    pub const fn minus_pt_by(power: &'static Amount, toughness: &'static Amount) -> Modification {
        Modification::pt_by(power, toughness, PtSigns::Minus)
    }

    /// [`Modification::ModifyPtBy`] with the given signs.
    pub const fn pt_by(
        power: &'static Amount,
        toughness: &'static Amount,
        signs: PtSigns,
    ) -> Modification {
        Modification::ModifyPtBy {
            power,
            toughness,
            signs,
        }
    }

    /// "Has [ability]", the ability at `index` of the source's [`Face::grants`], counting
    /// from 0: [`Modification::Grant`], as a card file writes it.
    pub const fn grant(index: u8) -> Modification {
        Modification::Grant(GrantIx::new(index))
    }

    /// "[Cards in a graveyard or hand] have [ability]", the ability at `index` of the source's
    /// [`Face::grants`]: [`Modification::GrantToCards`], as a card file writes it.
    pub const fn grant_to_cards(index: u8) -> Modification {
        Modification::GrantToCards(GrantIx::new(index))
    }

    /// "Loses [ability]", the ability at `index` of the affected permanent's own face,
    /// counting from 0: [`Modification::LoseAbility`], as a card file writes it.
    pub const fn lose(index: u8) -> Modification {
        Modification::LoseAbility(AbilityIx::new(index))
    }

    /// [`Modification::AddSubtypeWord`], as a card file writes it.
    #[allow(non_snake_case)]
    pub const fn AddSubtype(subtype: Subtype) -> Modification {
        Modification::AddSubtypeWord(SubtypeWord::new(subtype))
    }

    /// [`Modification::SetSubtypeWord`], as a card file writes it.
    #[allow(non_snake_case)]
    pub const fn SetSubtype(subtype: Subtype) -> Modification {
        Modification::SetSubtypeWord(SubtypeWord::new(subtype))
    }

    /// [`Modification::SetLandTypeWords`], as a card file writes it.
    #[allow(non_snake_case)]
    pub const fn SetLandTypes(types: BasicLandTypes) -> Modification {
        Modification::SetLandTypeWords(LandTypeWords::new(types))
    }

    /// [`Modification::SetColorWords`], as a card file writes it.
    #[allow(non_snake_case)]
    pub const fn SetColors(colors: Colors) -> Modification {
        Modification::SetColorWords(ColorWords::new(colors))
    }

    /// [`Modification::AddColorWords`], as a card file writes it.
    #[allow(non_snake_case)]
    pub const fn AddColors(colors: Colors) -> Modification {
        Modification::AddColorWords(ColorWords::new(colors))
    }
}
