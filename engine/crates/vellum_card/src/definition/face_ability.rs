//! Identifiers for an ability printed on a face ([`FaceAbility`]) or of an object in play
//! ([`ObjectAbility`]).

#[cfg(doc)]
use super::Face;
use crate::index::{AbilityIx, GrantIx};

/// An ability printed on a face, as a stack entry names it: one the face has itself, by its
/// index in [`Face::abilities`], or one the face grants to another object, by its index in
/// [`Face::grants`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceAbility {
    Own(AbilityIx),
    Grant(GrantIx),
}

impl FaceAbility {
    /// The face's own ability at `index`, counting from 0.
    pub const fn own(index: u8) -> FaceAbility {
        FaceAbility::Own(AbilityIx::new(index))
    }

    /// A byte that tells the abilities of one face apart, for a record that names an ability
    /// by a number: an own ability's index or 128 more than a grant's.
    pub const fn number(self) -> u8 {
        match self {
            FaceAbility::Own(i) => i.get(),
            FaceAbility::Grant(i) => 128 | i.get(),
        }
    }
}

/// The face's first own ability: the value a fixed list's unused places hold.
impl Default for FaceAbility {
    fn default() -> FaceAbility {
        FaceAbility::own(0)
    }
}

/// An ability of an object, as a decision to activate it names it: one of its face up's
/// own, by its index in [`Face::abilities`], the `k`th ability other objects grant it,
/// counting those in the order they were granted, of a merged permanent, an ability of
/// a card under its top card ([CR 702.140e]): "A mutated permanent has all abilities of each
/// card and token that represents it." That one is named by the card's place among the
/// faces the permanent has every ability of, counting from the top of the pile down, and
/// its index on that card's face, or the `k`th ability lent to it by a row of the state's
/// table of grants ([`crate::Modification::Lend`]), or the `k`th ability effects gave a card
/// that is no permanent ([`crate::Effect::GrantCardAbility`]). All counts are the state's,
/// indexes into no list of a definition, so they are plain numbers.
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObjectAbility {
    Own(AbilityIx),
    Granted(u8),
    Merged(u8, AbilityIx),
    Lent(u8, u8),
    CardGrant(u8),
}

impl ObjectAbility {
    /// The object's own ability at `index` of its face up, counting from 0.
    pub const fn own(index: u8) -> ObjectAbility {
        ObjectAbility::Own(AbilityIx::new(index))
    }
}

impl Default for ObjectAbility {
    fn default() -> ObjectAbility {
        ObjectAbility::own(0)
    }
}
