//! Transmute ([CR 702.53a]) and transfigure ([CR 702.71a]): activated abilities that give up
//! their own object to search a library for a card with the same mana value.
//!
//! [CR 702.53a]: https://yawgatog.com/resources/magic-rules/#R70253a
//! [CR 702.71a]: https://yawgatog.com/resources/magic-rules/#R70271a

use crate::characteristics::Types;
use crate::cost::{Cost, CostPart};
use crate::effect::build::search;
use crate::effect::{Amount, Comparison, Effect, Found, Objects, Players};
use crate::filter::{Filter, Stat, StatValue};
use crate::mana::ManaCost;

use super::{Ability, Behavior};

/// "With the same mana value as this". The cost has moved the object by the time the search
/// happens, so its mana value is read as it last was (see CR 608.2h).
const SAME_MANA_VALUE: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::Equal,
    StatValue::Amount(&Amount::ManaValue(Objects::This)),
);

/// "Search your library for a card with the same mana value as the discarded card, reveal that
/// card, and put it into your hand. Then shuffle your library." (CR 702.53a)
static TRANSMUTE_SEARCH: Effect = search(Players::You, SAME_MANA_VALUE, Found::RevealToHand);

/// "Search your library for a creature card with the same mana value as this permanent and put it
/// onto the battlefield. Then shuffle your library." (CR 702.71a)
static TRANSFIGURE_SEARCH: Effect = search(
    Players::You,
    Filter::All(&[Filter::Types(Types::CREATURE), SAME_MANA_VALUE]),
    Found::ThatCardOntoBattlefield,
);

impl Ability {
    /// Transmute ([CR 702.53a]): "“Transmute [cost]” means “[Cost], Discard this card: Search
    /// your library for a card with the same mana value as the discarded card, reveal that card,
    /// and put it into your hand. Then shuffle your library. Activate only as a sorcery.”" It
    /// functions only in a hand, and is no cycling ability. Tolaria West.
    ///
    /// [CR 702.53a]: https://yawgatog.com/resources/magic-rules/#R70253a
    pub const fn transmute(mana: ManaCost) -> Ability {
        Ability::activated(Cost::of(mana, &[CostPart::DISCARD]))
            .in_hand()
            .as_a_sorcery()
            .effect(&TRANSMUTE_SEARCH)
    }

    /// Whether this is a transmute ability ([`Ability::transmute`]).
    pub fn is_transmute(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const TRANSMUTE_SEARCH))
    }

    /// Transfigure ([CR 702.71a]): "“Transfigure [cost]” means “[Cost], Sacrifice this
    /// permanent: Search your library for a creature card with the same mana value as this
    /// permanent and put it onto the battlefield. Then shuffle your library. Activate only as a
    /// sorcery.”" Fleshwrither.
    ///
    /// [CR 702.71a]: https://yawgatog.com/resources/magic-rules/#R70271a
    pub const fn transfigure(mana: ManaCost) -> Ability {
        Ability::activated(Cost::of(mana, &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&TRANSFIGURE_SEARCH)
    }

    /// Whether this is a transfigure ability ([`Ability::transfigure`]).
    pub fn is_transfigure(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const TRANSFIGURE_SEARCH))
    }

    /// Whether this ability reads, as it resolves, the card that its cost moved out of a hand or
    /// a graveyard: scavenge its power, transmute its mana value. The card is a new object by
    /// then (see CR 400.7), so what it was is kept as it leaves.
    pub fn reads_its_moved_card(&self) -> bool {
        self.is_scavenge() || self.is_transmute()
    }
}
