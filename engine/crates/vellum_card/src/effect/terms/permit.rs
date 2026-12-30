//! What a permission to cast makes the card it is about ([`super::CastTerms`]).

use crate::characteristics::Types;
use crate::cost::KeyedPlace;
use crate::effect::CastTerms;
use crate::filter::Filter;
use crate::words::ColorWords;

impl CastTerms {
    /// The color of "you may cast red spells from among them", a kind of spell that a permission
    /// that lasts can keep ([`CastTerms::spell`]). `None` for spells of either of two colors, which
    /// no permission keeps.
    #[must_use]
    pub const fn of_one_color(&self) -> Option<ColorWords> {
        match self.spell {
            Some(&Filter::ColorWords(color)) if color.is_one() => Some(color),
            _ => None,
        }
    }
}

/// What a permission to cast makes the exiled card it is about: nothing more, plotted, foretold
/// or warped. A card is one of these only while such a permission is on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PermitStatus {
    #[default]
    None,
    /// A plotted card ([CR 702.170d](https://yawgatog.com/resources/magic-rules/#R702170d)):
    /// "A plotted card's owner may cast it from exile without paying its mana cost during their
    /// main phase while the stack is empty during any turn after the turn in which it became
    /// plotted."
    Plotted,
    /// A foretold card ([CR 702.143a](https://yawgatog.com/resources/magic-rules/#R702143a)):
    /// "They may cast that card after the current turn has ended by paying any foretell cost it
    /// has rather than paying that spell's mana cost."
    Foretold,
    /// A card its player may use only while they meet the granting card's condition
    /// ([`CastTerms::only_if`]). Only a permission in the game has it: the terms a card
    /// writes leave the status [`PermitStatus::None`].
    Conditional,
    /// A warped card ([CR 702.185b](https://yawgatog.com/resources/magic-rules/#R702185b)): "A
    /// warped card in exile is one that was exiled by the delayed triggered ability created by
    /// a warp ability." The permission that ability starts makes it one, so the two end
    /// together as the card leaves exile.
    Warped,
    /// A card in a graveyard that an effect gave harmonize, its cost the card's mana cost
    /// ([`crate::Effect::GainGraveyardCast`]). The permission lets its player cast the card for
    /// that cost and in no other way, so nothing else that reads permissions to cast finds it.
    Harmonized,
    /// A foretold card whose foretell cost is its mana cost reduced by {2}, which the effect that
    /// gave it foretell gave it too ([CR 702.143d]): "That effect may give the card a foretell
    /// cost." The permission keeps that cost, because the effect may have ended by the time the
    /// card is cast. Dream Devourer.
    ///
    /// [CR 702.143d]: https://yawgatog.com/resources/magic-rules/#R702143d
    ForetoldForLess,
    /// A card that has an affinity as the spell its player casts under the permission
    /// ([`CastTerms::with_affinity`]), which the granting card names. Only a permission in the
    /// game has it: the terms a card writes leave the status [`PermitStatus::None`].
    WithAffinity,
    /// A card in a graveyard that an effect gave flashback for a cost with colored mana
    /// ([`crate::FlashbackCost::Mana`]): the one in this place among the game's
    /// [`crate::KeyedGrants`]. A cast for it is a way of its own to cast the card, as harmonize is,
    /// so nothing that looks for a permission to cast the card otherwise finds this one.
    FlashbackFor(KeyedPlace),
}

/// A permission keeps its status in one byte, which the places of the game's costs share with the
/// other statuses.
const _: () = assert!(size_of::<PermitStatus>() == 1);

impl PermitStatus {
    /// Whether the card is a foretold card, whatever gave it its foretell cost.
    #[must_use]
    pub const fn is_foretold(self) -> bool {
        matches!(self, PermitStatus::Foretold | PermitStatus::ForetoldForLess)
    }
}

impl CastTerms {
    /// Whether they are for creature spells, a kind of spell that a permission that lasts can keep
    /// ([`CastTerms::spell`]): "you may cast a creature spell from among cards exiled with this
    /// artifact", as Idol of Endurance says.
    #[must_use]
    pub const fn of_creatures(&self) -> bool {
        matches!(self.spell, Some(Filter::Types(types)) if types.0 == Types::CREATURE.0)
    }

    /// Whether they are for noncreature spells, a kind of spell that a permission that lasts can
    /// keep: "you may cast noncreature spells from among those cards", as Narset, Enlightened
    /// Master says.
    #[must_use]
    pub const fn of_noncreatures(&self) -> bool {
        matches!(self.spell, Some(Filter::Not(Filter::Types(types))) if types.0 == Types::CREATURE.0)
    }

    /// Whether they are for artifact spells, a kind of spell that a permission that lasts can keep:
    /// "you may cast an artifact spell from among them this turn", as Chiss-Goria, Forge Tyrant
    /// says.
    #[must_use]
    pub const fn of_artifacts(&self) -> bool {
        matches!(self.spell, Some(Filter::Types(types)) if types.0 == Types::ARTIFACT.0)
    }

    /// Whether they are for permanent spells, a kind of spell that a permission that lasts can
    /// keep: "you may cast permanent spells from among them", as Mind Flayer, the Shadow says.
    #[must_use]
    pub const fn of_permanents(&self) -> bool {
        matches!(self.spell, Some(Filter::Types(types)) if types.0 == Types::PERMANENT.0)
    }

    /// "You may play lands from among those cards": these terms for land cards alone. A card is
    /// played as a land with any face that is one ([CR 712.9]), and no spell is a land, so none is
    /// cast under them ([`CastTerms::spell`]).
    ///
    /// [CR 712.9]: https://yawgatog.com/resources/magic-rules/#R7129
    #[must_use]
    pub const fn lands_alone(self) -> CastTerms {
        self.played().spells(&Filter::Types(Types::LAND))
    }

    /// Whether they are for playing lands alone ([`CastTerms::lands_alone`]).
    #[must_use]
    pub const fn of_lands(&self) -> bool {
        self.played && matches!(self.spell, Some(Filter::Types(types)) if types.0 == Types::LAND.0)
    }

    /// The permission of a foretold card whose foretell cost is its mana cost reduced by {2}: on a
    /// later turn, for that cost ([`PermitStatus::ForetoldForLess`]).
    pub const FORETOLD_FOR_LESS: CastTerms = CastTerms {
        status: PermitStatus::ForetoldForLess,
        ..CastTerms::FORETOLD
    };

    /// The most cards [`CastTerms::max_casts`] can say.
    pub const MOST_CASTS: u8 = 15;

    /// These terms, for one spell from among all the cards, as Chandra, Hope's Beacon says "you
    /// may cast an instant or sorcery spell from among those exiled cards". Once a spell is cast
    /// under one of the permissions, the others that the same instruction gave end (see
    /// [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
    /// player to cast it". A land played under them counts too where they let the cards be played
    /// ([`CastTerms::played`]): "you may play one of those cards".
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    #[must_use]
    pub const fn once(self) -> CastTerms {
        self.up_to(1)
    }

    /// [`CastTerms::once`] for a larger number of cards, as March of Reckless Joy says "you may play
    /// up to two of those cards". The number is from 1 to [`CastTerms::MOST_CASTS`].
    #[must_use]
    pub const fn up_to(self, most: u8) -> CastTerms {
        CastTerms {
            max_casts: Some(most),
            ..self
        }
    }

    /// These terms, with "if you cast a spell this way, pay life equal to its mana value rather than
    /// paying its mana cost", as Nashi, Moon Sage's Scion says: an alternative cost ([CR 118.9]), so
    /// the spell is cast in no other way under the permission, no other alternative cost joins it, X
    /// is 0, and additional costs are paid as well. The mana value is that of the face cast. A land
    /// played under the same permission costs no life. Never with another cost paid rather than the
    /// mana cost, and only of cards that are not in a hand.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    #[must_use]
    pub const fn pay_life_mana_value(self) -> CastTerms {
        CastTerms {
            pay_life_mana_value: true,
            ..self
        }
    }
}
