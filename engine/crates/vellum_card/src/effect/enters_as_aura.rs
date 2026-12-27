//! Whether an instruction puts a card that is no Aura onto the battlefield as one ("return it to
//! the battlefield. It's an Aura enchantment with enchant creature you control"): the changes of
//! [`PutOnto::changed`] set its subtype to Aura and grant it an enchant ability of the face that
//! says so. Its controller then chooses what it enchants as for any Aura that no spell put there
//! (see CR 303.4f).
//!
//! It also says whether a permanent already on the battlefield makes itself an Aura the same way
//! ("it becomes an Aura with enchant creature").

use crate::continuous::Modification;
use crate::effect::{Effect, Objects, PutOnto};
use crate::{Ability, AbilityKind, Face, Subtype, TargetSpec, Words};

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

impl Face {
    /// What a permanent with this face may enchant once an instruction of one of its own abilities
    /// has made it an Aura ("it becomes an Aura with enchant creature"): the target of the enchant
    /// ability that the same instruction grants it. `None` for a face with no such instruction,
    /// as one whose card is an Aura already ([`Face::enchant_spec`]).
    #[must_use]
    pub fn becomes_aura_enchanting(&self) -> Option<&'static TargetSpec> {
        self.abilities
            .iter()
            .flat_map(Ability::data_effects)
            .find_map(|effect| {
                let mut found = None;
                effect.any_instruction(&mut |instruction| {
                    if let Effect::Modify {
                        objects: Objects::This,
                        modifications,
                        ..
                    } = instruction
                        && enters_as_aura(modifications)
                    {
                        found = self.enchant_granted(modifications);
                    }
                    found.is_some()
                });
                found
            })
    }

    /// What the enchant ability among the abilities that `modifications` grant allows.
    fn enchant_granted(&self, modifications: &[Modification]) -> Option<&'static TargetSpec> {
        modifications.iter().find_map(|modification| {
            let Modification::Grant(ix) = modification else {
                return None;
            };
            let ability = self.grants.get(ix.index())?;
            (ability.kind() == AbilityKind::Spell)
                .then(|| ability.targets().first())
                .flatten()
        })
    }
}
