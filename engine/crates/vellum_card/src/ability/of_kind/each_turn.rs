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

/// What a permission to cast one spell from your graveyard each turn for the spell's own costs says
/// besides which spells it is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EachTurnSays {
    /// Nothing more ([`Ability::cast_from_graveyard_each_turn`]).
    Nothing,
    /// "If you cast a spell this way, that artifact creature enters with a finality counter on it."
    /// ([`Ability::cast_from_graveyard_each_turn_entering`]).
    EntersWith(CounterKind),
    /// "If you cast a spell this way, that artifact enters tapped."
    /// ([`Ability::cast_from_graveyard_each_turn_tapped`]).
    EntersTapped,
    /// Only cards in the graveyard that this filter accepts may be cast
    /// ([`Ability::cast_from_graveyard_each_turn_among`],
    /// [`Ability::play_from_graveyards_each_turn_among`],
    /// [`Ability::play_one_from_graveyard_each_turn_among`]).
    Among(&'static Filter),
}

/// How the permanent that a spell cast under such a permission becomes enters.
#[derive(Clone, Copy, Debug)]
pub(in crate::ability) enum Entering {
    WithCounter(CounterKind),
    Tapped,
}

/// The cards a permission to cast one spell from your graveyard each turn is for
/// ([`Ability::cast_from_graveyard_each_turn_among`]), or one to play a land and cast a spell from
/// any graveyard ([`Ability::play_from_graveyards_each_turn_among`]), or one to do either from your own
/// ([`Ability::play_one_from_graveyard_each_turn_among`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EachTurnAmong {
    /// The spells that may be cast so, read of what the spell itself is. Nothing in it may turn on
    /// the value of X.
    pub spells: Filter,
    /// The cards in the graveyard that may be cast so, read of the card there.
    pub cards: Filter,
}

/// A permission whose terms are written apart.
#[derive(Clone, Copy, Debug)]
pub(in crate::ability) enum OnTerms {
    Cast(&'static EachTurnCast),
    Among(&'static EachTurnAmong),
    /// A land as well as a spell, and from every graveyard.
    PlayAmongAll(&'static EachTurnAmong),
    /// A land or a spell, not both, and from its controller's own graveyard.
    PlayOneAmong(&'static EachTurnAmong),
}

impl OnTerms {
    /// The spells that may be cast for their own costs alone, if that is what it says.
    pub(super) const fn at_no_cost(self) -> Option<&'static Filter> {
        match self {
            OnTerms::Cast(terms) if terms.parts.is_empty() => Some(&terms.spells),
            OnTerms::Cast(_) => None,
            OnTerms::Among(among) | OnTerms::PlayAmongAll(among) | OnTerms::PlayOneAmong(among) => {
                Some(&among.spells)
            }
        }
    }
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
            of_kind: OfKind::CastFromGraveyard(spells, Some(Entering::WithCounter(enters_with))),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "Once during each of your turns, you may cast an artifact spell from your graveyard. If you
    /// cast a spell this way, that artifact enters tapped.": [`Ability::cast_from_graveyard_each_turn`]
    /// whose spell becomes a permanent that enters tapped ([CR 614.1c]): "Effects that read
    /// “[This permanent] enters with . . . ,” “As [this permanent] enters . . . ,” or “[This
    /// permanent] enters as . . . ” are replacement effects." It is about the spell, so it holds even
    /// if the permanent that gave the permission has left. The use counts from when the spell begins
    /// to be cast, so nothing in `spells` may turn on the value of X. Edgar, Master Machinist.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    pub const fn cast_from_graveyard_each_turn_tapped(spells: &'static Filter) -> Ability {
        Ability {
            of_kind: OfKind::CastFromGraveyard(spells, Some(Entering::Tapped)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "Once during each of your turns, you may cast a creature spell from among cards in your
    /// graveyard that were put there from anywhere other than the battlefield this turn.":
    /// [`Ability::cast_from_graveyard_each_turn`] for only the cards that [`EachTurnAmong::cards`]
    /// accepts, read of the card in the graveyard as its spell begins to be cast ([CR 601.3]): "A
    /// player can begin to cast a spell only if a rule or effect allows that player to cast it".
    /// Banon, the Returners' Leader.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    pub const fn cast_from_graveyard_each_turn_among(among: &'static EachTurnAmong) -> Ability {
        Ability {
            of_kind: OfKind::CastFromGraveyardPaying(OnTerms::Among(among)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "During each of your turns, you may play a land and cast a spell from among cards in graveyards
    /// that were put there from libraries this turn.": the cards are those of every graveyard that
    /// [`EachTurnAmong::cards`] accepts, read of the card there as it is played ([CR 601.3]): "A player
    /// can begin to cast a spell only if a rule or effect allows that player to cast it". The land and
    /// the spell are each once a turn, and using one leaves the other. A land played this way uses a
    /// land play, whatever [`EachTurnAmong::spells`] says. A static ability of a permanent, so a second
    /// one allows another land and another spell. Coram, the Undertaker.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    pub const fn play_from_graveyards_each_turn_among(among: &'static EachTurnAmong) -> Ability {
        Ability {
            of_kind: OfKind::CastFromGraveyardPaying(OnTerms::PlayAmongAll(among)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The terms of [`Ability::play_from_graveyards_each_turn_among`], if this is one.
    #[inline]
    pub const fn plays_among_graveyards(&self) -> Option<&'static EachTurnAmong> {
        if let OfKind::CastFromGraveyardPaying(OnTerms::PlayAmongAll(among)) = self.of_kind {
            Some(among)
        } else {
            None
        }
    }

    /// "Once during each of your turns, you may play a land or cast a permanent spell from among cards
    /// in your graveyard that were put there from your library this turn.": the cards are those of your
    /// graveyard that [`EachTurnAmong::cards`] accepts, read of the card there as it is played
    /// ([CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that player to
    /// cast it". The land and the spell share one use a turn. A land played this way uses a land play,
    /// whatever [`EachTurnAmong::spells`] says. A static ability of a permanent, so a second one, or
    /// the same card come back as a new object, gives another use. Kagha, Shadow Archdruid.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    pub const fn play_one_from_graveyard_each_turn_among(among: &'static EachTurnAmong) -> Ability {
        Ability {
            of_kind: OfKind::CastFromGraveyardPaying(OnTerms::PlayOneAmong(among)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The terms of [`Ability::play_one_from_graveyard_each_turn_among`], if this is one.
    #[inline]
    pub const fn plays_one_among_graveyard(&self) -> Option<&'static EachTurnAmong> {
        if let OfKind::CastFromGraveyardPaying(OnTerms::PlayOneAmong(among)) = self.of_kind {
            Some(among)
        } else {
            None
        }
    }

    /// What a permission to cast a spell from a graveyard once each turn for its own costs says
    /// besides which spells it is for.
    #[inline]
    pub const fn graveyard_cast_says(&self) -> EachTurnSays {
        if let OfKind::CastFromGraveyard(_, Some(entering)) = self.of_kind {
            match entering {
                Entering::WithCounter(kind) => EachTurnSays::EntersWith(kind),
                Entering::Tapped => EachTurnSays::EntersTapped,
            }
        } else if let OfKind::CastFromGraveyardPaying(
            OnTerms::Among(among) | OnTerms::PlayAmongAll(among) | OnTerms::PlayOneAmong(among),
        ) = self.of_kind
        {
            EachTurnSays::Among(&among.cards)
        } else {
            EachTurnSays::Nothing
        }
    }

    /// Whether this is a permission for a spell's own costs that says something of the spell cast
    /// under it or of the card it was ([`Ability::graveyard_cast_says`]), or that the spell is
    /// exiled afterwards ([`Ability::exiles_graveyard_cast`]). A cast uses such a permission as it
    /// begins.
    #[inline]
    pub const fn marks_graveyard_cast(&self) -> bool {
        self.exiles_graveyard_cast() || !matches!(self.graveyard_cast_says(), EachTurnSays::Nothing)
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
            of_kind: OfKind::CastFromGraveyardPaying(OnTerms::Cast(terms)),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The terms of a permission to cast a spell from a graveyard once each turn
    /// ([`Ability::cast_from_graveyard_each_turn_paying`]), whether or not it asks for a cost.
    #[inline]
    pub const fn graveyard_cast_terms(&self) -> Option<&'static EachTurnCast> {
        if let OfKind::CastFromGraveyardPaying(OnTerms::Cast(terms)) = self.of_kind {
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

impl Ability {
    /// "You may cast this card from your graveyard by paying 2 life in addition to paying its
    /// other costs", as an ability that a card is granted, such as an ability sticker's. The
    /// permission works while the card with the ability is in its owner's graveyard (see
    /// [CR 113.6]), and the cast is one for [`crate::CastingOption::FromGraveyard`] with `parts`.
    /// A card that says this of itself lists that option among its own casting options instead,
    /// since the engine reads this ability only where it was granted.
    ///
    /// [CR 113.6]: https://yawgatog.com/resources/magic-rules/#R1136
    pub const fn cast_this_from_graveyard_paying(parts: &'static [CostPart]) -> Ability {
        assert!(
            matches!(parts, [CostPart::Life(_)]),
            "life is the only cost this permission has been asked for"
        );
        Ability {
            of_kind: OfKind::CastThisFromGraveyard(parts),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// What [`Ability::cast_this_from_graveyard_paying`] asks for, if that is what it is.
    #[inline]
    pub const fn cast_this_from_graveyard(&self) -> Option<&'static [CostPart]> {
        if let OfKind::CastThisFromGraveyard(parts) = self.of_kind {
            Some(parts)
        } else {
            None
        }
    }
}
