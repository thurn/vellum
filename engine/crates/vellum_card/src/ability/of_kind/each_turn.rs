//! A permanent's permission to cast one spell from a graveyard on each of its controller's turns
//! for a cost beside the spell's other costs, or with the spell exiled afterwards ([`EachTurnCast`]).

use crate::CounterKind;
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
    /// effect". With none, the spell is cast for its own costs.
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
    /// "Once during each of your turns, you may cast an artifact creature spell from your graveyard.
    /// If you cast a spell this way, that artifact creature enters with a finality counter on it.":
    /// [`Ability::cast_from_graveyard_each_turn`] whose spell becomes a permanent that enters with a
    /// counter of kind `enters_with`. The use counts from when the spell begins to be cast, so
    /// nothing in `spells` may turn on the value of X. Overflow Submatrix.
    pub const fn cast_from_graveyard_each_turn_entering(
        spells: &'static Filter,
        enters_with: CounterKind,
    ) -> Ability {
        Ability {
            of_kind: OfKind::CastFromGraveyard(spells, Some(enters_with)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The counter that the permanent a spell cast under this permission becomes enters with
    /// ([`Ability::cast_from_graveyard_each_turn_entering`]).
    #[inline]
    pub const fn graveyard_cast_counter(&self) -> Option<CounterKind> {
        if let OfKind::CastFromGraveyard(_, counter) = self.of_kind {
            counter
        } else {
            None
        }
    }

    /// Whether this is a permission for a spell's own costs that says something of the spell cast
    /// under it: that it is exiled afterwards ([`Ability::exiles_graveyard_cast`]), or that its
    /// permanent enters with a counter ([`Ability::graveyard_cast_counter`]).
    #[inline]
    pub const fn marks_graveyard_cast(&self) -> bool {
        self.exiles_graveyard_cast() || self.graveyard_cast_counter().is_some()
    }

    /// "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard
    /// by sacrificing a creature in addition to paying its other costs. If a spell cast this way
    /// would be put into your graveyard, exile it instead." It is
    /// [`Ability::cast_from_graveyard_each_turn`] with the additional cost of
    /// [`EachTurnCast::parts`], a static ability of a permanent, so a second such permanent allows a
    /// second cast. The use counts from when the spell begins to be cast, whatever becomes of the
    /// spell. Maestros Ascendancy.
    ///
    /// With no parts, the spell is cast for its own costs and [`EachTurnCast::exiled_instead`] is all
    /// that the permission adds: "Once during each of your turns, you may cast an instant or sorcery
    /// spell from your graveyard. If a spell cast this way would be put into your graveyard, exile it
    /// instead." Kess, Dissident Mage.
    pub const fn cast_from_graveyard_each_turn_paying(terms: &'static EachTurnCast) -> Ability {
        assert!(
            !terms.parts.is_empty() || terms.exiled_instead,
            "one that asks and says nothing more is cast_from_graveyard_each_turn"
        );
        Ability {
            of_kind: OfKind::CastFromGraveyardPaying(terms),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The terms of a permission to cast a spell from a graveyard once each turn
    /// ([`Ability::cast_from_graveyard_each_turn_paying`]), whether or not it asks for a cost.
    #[inline]
    pub const fn graveyard_cast_terms(&self) -> Option<&'static EachTurnCast> {
        if let OfKind::CastFromGraveyardPaying(terms) = self.of_kind {
            Some(terms)
        } else {
            None
        }
    }

    /// The same terms where they ask for a cost, which makes a way of casting of its own
    /// ([`EachTurnCast::grant`]). A permission that asks for none is among those of
    /// [`Ability::graveyard_cast`].
    #[inline]
    pub const fn graveyard_cast_paying(&self) -> Option<&'static EachTurnCast> {
        match self.graveyard_cast_terms() {
            Some(terms) if !terms.parts.is_empty() => Some(terms),
            _ => None,
        }
    }

    /// Whether this is a permission for a spell's own costs that has the spell exiled where it would
    /// be put into the graveyard ([`EachTurnCast::exiled_instead`]).
    #[inline]
    pub const fn exiles_graveyard_cast(&self) -> bool {
        match self.graveyard_cast_terms() {
            Some(terms) => terms.parts.is_empty() && terms.exiled_instead,
            None => false,
        }
    }
}
