//! What makes a permanent an Aura in place.

use crate::characteristics::{Subtype, Types};
use crate::continuous::Modification;

/// "This creature loses this ability and becomes an Aura enchantment with [the first ability of its
/// `.grants(...)`]", such as "enchant creature", said by an activated ability of itself. It loses its
/// other card types and their subtypes ([CR 205.1a]). It is the same object, so it does not enter
/// again. Attach it with the next instruction. Calming Licid.
///
/// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
pub const LOSES_THIS_AND_BECOMES_AURA: &[Modification] = &[
    Modification::LoseThisAbility,
    Modification::SetTypes(Types::ENCHANTMENT),
    Modification::SetSubtype(Subtype::Aura),
    Modification::grant(0),
];
