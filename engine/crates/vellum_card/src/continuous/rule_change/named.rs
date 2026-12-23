//! How a rule change names sources by a chosen card name.

#[cfg(doc)]
use super::Governed;
#[cfg(doc)]
use crate::Replacement;

/// The sources a [`Governed::ActivateAbilities`] or [`Governed::CastNamed`] names, by their
/// names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Named {
    /// Those with the card name the permanent with the ability chose as it entered
    /// ([`Replacement::choose_as_enters`]), read from each source's copiable values: a copy
    /// of a card of that name has it, and a face-down permanent has no name
    /// ([CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a)): it "becomes a 2/2
    /// face-down creature with no text, no name, no subtypes, and no mana cost."
    Chosen,
}
