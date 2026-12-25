//! A permanent's permission to cast one spell from a graveyard on each of its controller's turns
//! for a cost beside the spell's other costs ([`EachTurnCast`]).

use crate::ability::{Ability, AbilityKind};
use crate::cost::{AddedBy, AddedGrant, CostPart};
use crate::filter::Filter;

use super::OfKind;

/// What a permission to cast one spell from your graveyard each turn allows and asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EachTurnCast {
    /// The spells that may be cast so, read of what the spell itself is. Nothing in it may turn on
    /// the value of X.
    pub spells: Filter,
    /// What is paid beside the spell's other costs, an additional cost ([CR 118.8]): "An additional
    /// cost is a cost listed in a spell's rules text, or applied to a spell or ability from another
    /// effect".
    ///
    /// [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
    pub parts: &'static [CostPart],
    /// "If a spell cast this way would be put into your graveyard, exile it instead."
    pub exiled_instead: bool,
}

impl EachTurnCast {
    /// The game's grant of a way to cast that this permission offers.
    pub const fn grant(&self) -> AddedGrant {
        AddedGrant {
            by: AddedBy::EachTurn,
            spells: self.spells,
            parts: self.parts,
            enters_with: None,
            exiled_instead: self.exiled_instead,
        }
    }
}

impl Ability {
    /// "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard
    /// by sacrificing a creature in addition to paying its other costs. If a spell cast this way
    /// would be put into your graveyard, exile it instead." It is
    /// [`Ability::cast_from_graveyard_each_turn`] with the additional cost of
    /// [`EachTurnCast::parts`], a static ability of a permanent, so a second such permanent allows a
    /// second cast. The use counts from when the spell begins to be cast, whatever becomes of the
    /// spell. Maestros Ascendancy.
    pub const fn cast_from_graveyard_each_turn_paying(terms: &'static EachTurnCast) -> Ability {
        assert!(
            !terms.parts.is_empty(),
            "one with no cost is cast_from_graveyard_each_turn"
        );
        Ability {
            of_kind: OfKind::CastFromGraveyardPaying(terms),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The terms of a permission to cast a spell from a graveyard once each turn for a cost
    /// ([`Ability::cast_from_graveyard_each_turn_paying`]).
    #[inline]
    pub const fn graveyard_cast_paying(&self) -> Option<&'static EachTurnCast> {
        if let OfKind::CastFromGraveyardPaying(terms) = self.of_kind {
            Some(terms)
        } else {
            None
        }
    }
}
