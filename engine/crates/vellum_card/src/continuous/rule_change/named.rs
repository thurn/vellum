//! How a rule change names sources by a chosen card name.

use super::Governed;
#[cfg(doc)]
use crate::Replacement;
use crate::{Filter, Objects, SpecIx};

/// The sources a [`Governed::ActivateAbilities`], [`Governed::CastNamed`] or
/// [`Governed::PlayLandsNamed`] names, by their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Named {
    /// Those with the card name the permanent with the ability chose as it entered
    /// ([`Replacement::choose_as_enters`]), or with either of the names two players chose
    /// ([`Replacement::choose_names_with_opponent_as_enters`]), read from each source's copiable values: a copy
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
    /// [`Governed::CastNamed`] and [`Governed::PlayLandsNamed`] of a resolving effect say it.
    /// Academic Probation, Conjurer's Ban.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    SpellChosen,
    /// Those with a name in common with a card in exile that an ability of the permanent with this
    /// one exiled ([`crate::Objects::ExiledWithThis`]), as "Your opponents can't cast spells with
    /// the same name as the exiled card." says ([CR 607.2a]): "The second ability refers only to
    /// cards in the exile zone that were put there as a result of an instruction to exile them in
    /// the first ability." With no such card it names nothing. Only [`Governed::CastNamed`] of a
    /// static ability says it. Ashiok's Erasure.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExiledWithThis,
    /// Those with the same name as a permanent that matches, as "Players can't cast spells with the
    /// same name as a nontoken permanent." says ([CR 201.2a]): "Two or more objects have the same
    /// name if they have at least one name in common, even if one or more of those objects have
    /// additional names. An object with no name doesn't have the same name as any other object,
    /// including another object with no name." The permanents are those on the battlefield now,
    /// whoever controls them, and the filter is read for the controller of the permanent that says
    /// it. A spell on the stack is no permanent. Only [`Governed::CastNamed`] and
    /// [`Governed::PlayLandsNamed`] of a static ability say it. Cornered Market.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    OfPermanent(&'static Filter),
    /// [`Named::OfPermanent`] of the cards without the supertype basic alone, as "Players can't
    /// play nonbasic lands with the same name as a nontoken permanent." says. Only
    /// [`Governed::PlayLandsNamed`] says it. Cornered Market.
    NonbasicOfPermanent(&'static Filter),
    /// The names the first target had immediately before it left the battlefield, as "Return target
    /// creature an opponent controls to its owner's hand. That creature's owner can't cast spells
    /// with the same name as that creature until your next turn." says ([CR 608.2h]): "if the
    /// effect has moved it from a public zone to a hidden zone, the effect uses the object’s last
    /// known information." A target the effect has not moved is read as it is. The effect keeps the
    /// names it began with. A target with no name, as a face-down creature, starts no rule change.
    /// Only [`Governed::CastNamed`] of a resolving effect says it, of [`crate::Players::OwnerOf`] a
    /// target, or of you, each opponent or each player. Reflector Mage.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    FirstTarget,
}

impl Governed {
    /// The objects that the ability making this rule change must be able to name, which its check
    /// looks for: the creatures that must block, or the target whose names no spell may have
    /// ([`Named::FirstTarget`]).
    pub(crate) const fn objects_it_must_have(&self) -> Option<&'static Objects> {
        const TARGET: Objects = Objects::Target(SpecIx::new(0));
        if let Governed::RequireBlock { blockers, .. } = self {
            Some(blockers)
        } else if let Governed::CastNamed(Named::FirstTarget) = self {
            Some(&TARGET)
        } else {
            None
        }
    }
}

impl Named {
    /// The permanents whose names these are, if they are read from permanents.
    pub const fn permanents(self) -> Option<&'static Filter> {
        if let Named::OfPermanent(permanents) | Named::NonbasicOfPermanent(permanents) = self {
            Some(permanents)
        } else {
            None
        }
    }
}
