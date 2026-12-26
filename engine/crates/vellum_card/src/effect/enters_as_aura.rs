//! Whether an instruction puts a card that is no Aura onto the battlefield as one ("return it to
//! the battlefield. It's an Aura enchantment with enchant creature you control"): the changes of
//! [`PutOnto::changed`] set its subtype to Aura and grant it an enchant ability of the face that
//! says so. Its controller then chooses what it enchants as for any Aura that no spell put there
//! (see CR 303.4f).

use crate::continuous::Modification;
use crate::effect::{Effect, PutOnto};
use crate::{Ability, Subtype, Words};

/// Whether a permanent that enters with `changed` enters as an Aura whatever its card is.
#[must_use]
pub fn enters_as_aura(changed: &[Modification]) -> bool {
    changed.iter().any(|modification| {
        if let Modification::SetSubtypeWord(word) | Modification::AddSubtypeWord(word) =
            modification
        {
            word.read(&Words::NONE) == Subtype::Aura
        } else {
            false
        }
    })
}

impl Effect {
    /// Whether this instruction, or one inside it, puts a card onto the battlefield as an Aura
    /// ([`enters_as_aura`]).
    #[must_use]
    pub fn makes_aura_enter(&self) -> bool {
        self.any(&|effect| {
            matches!(
                effect,
                Effect::PutOntoBattlefield(PutOnto { changed, .. })
                    | Effect::PutOntoAttached {
                        put: PutOnto { changed, .. },
                        ..
                    } if enters_as_aura(changed)
            )
        })
    }
}

impl Ability {
    /// Whether an instruction of this ability puts a card onto the battlefield as an Aura
    /// ([`enters_as_aura`]).
    #[must_use]
    pub fn makes_aura_enter(&self) -> bool {
        self.data_effects().any(Effect::makes_aura_enter)
    }
}
