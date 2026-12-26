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
    /// Those with the card name chosen as the spell or ability that starts the rule change
    /// resolves ([`crate::Effect::ChooseValue`], before it in the same sequence), as "Choose a
    /// nonland card name. Opponents can't cast spells with the chosen name until your next turn."
    /// says ([CR 608.2d]): "If an effect of a spell or ability offers any choices other than
    /// choices already made as part of casting the spell, activating the ability, or otherwise
    /// putting the spell or ability on the stack, the player announces these while applying the
    /// effect." The effect keeps the name it began with, whatever becomes of its source. Only
    /// [`Governed::CastNamed`] of a resolving effect says it. Academic Probation.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    SpellChosen,
}
