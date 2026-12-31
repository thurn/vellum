//! Companion ([CR 702.139a]), a keyword ability that works outside the game: the condition
//! a starting deck must fulfil.
//!
//! [CR 702.139a]: https://yawgatog.com/resources/magic-rules/#R702139a

use super::{Ability, AbilityKind, OfKind};
use crate::filter::Filter;
use crate::ids::ZoneSet;

/// A condition on a starting deck: "each [card `each` accepts] in your starting deck [passes
/// `has`]". Each card is read as it is outside the game, a split card with both halves'
/// characteristics, and X in a mana cost counts as 0.
#[derive(Clone, Copy, Debug)]
pub struct DeckCondition {
    pub each: Filter,
    pub has: Filter,
}

/// A condition that a companion ability sets on a starting deck as a whole, which no test of each
/// card alone answers ([`DeckCondition`] is such a test). Each card is read as it is outside the
/// game, a split card with both halves' characteristics.
#[derive(Clone, Copy, Debug)]
pub enum DeckRule {
    /// "Your starting deck contains at least [this many] cards more than the minimum deck size."
    /// (Yorion, Sky Nomad). No deck has as many where the rules set its exact size, as those of
    /// Commander do ([CR 903.5a]): "Each deck must contain exactly 100 cards, including its
    /// commander."
    ///
    /// [CR 903.5a]: https://yawgatog.com/resources/magic-rules/#R9035a
    ExtraCards(u8),
    /// "Each [card the filter accepts] in your starting deck has a different name." (Lutri, the
    /// Spellchaser).
    UniqueNames(Filter),
    /// "Each [card the filter accepts] in your starting deck shares a card type.": some one card
    /// type is a type of every such card (Umori, the Collector).
    SharedCardType(Filter),
    /// "No card in your starting deck has more than one of the same mana symbol in its mana cost."
    /// (Jegantha, the Wellspring): [`crate::ManaCost::repeats_a_symbol`].
    NoDuplicateManaSymbols,
}

impl Ability {
    /// "A deck can have any number of cards named [this].", which changes how many copies of the
    /// card a constructed deck may hold ([CR 100.2a]): "A constructed deck may contain any number
    /// of basic land cards and no more than four of any card with a particular English name other
    /// than basic land cards." It works in no zone, so the rules of a game never read it, and
    /// Vellum does not check how many copies a deck holds. Cid, Timeless Artificer.
    ///
    /// [CR 100.2a]: https://yawgatog.com/resources/magic-rules/#R1002a
    pub const ANY_NUMBER_IN_DECK: Ability = Ability {
        of_kind: OfKind::AnyNumberInDeck,
        zones: ZoneSet::NONE,
        ..Ability::of(AbilityKind::Static)
    };

    /// Whether this is [`Ability::ANY_NUMBER_IN_DECK`].
    pub const fn is_any_number_in_deck(&self) -> bool {
        matches!(self.of_kind, OfKind::AnyNumberInDeck)
    }

    /// "A deck can have up to [n] cards named [this].", which raises how many copies of the
    /// card a constructed deck may hold ([CR 100.2a]): "A constructed deck may contain any number
    /// of basic land cards and no more than four of any card with a particular English name other
    /// than basic land cards." Like [`Ability::ANY_NUMBER_IN_DECK`], it works in no zone, and
    /// Vellum does not check how many copies a deck holds. Nazgûl.
    ///
    /// [CR 100.2a]: https://yawgatog.com/resources/magic-rules/#R1002a
    pub const fn up_to_in_deck(copies: u8) -> Ability {
        Ability {
            of_kind: OfKind::UpToInDeck(copies),
            zones: ZoneSet::NONE,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The limit of [`Ability::up_to_in_deck`].
    pub const fn deck_limit(&self) -> Option<u8> {
        if let OfKind::UpToInDeck(copies) = self.of_kind {
            Some(copies)
        } else {
            None
        }
    }

    /// "Remove this card from your deck before playing if you're not playing for ante."
    /// ([CR 407.3]): "When not playing for ante, players can’t include these cards in their
    /// decks or sideboards, and these cards can’t be brought into the game from outside the
    /// game." It works in no zone: the table of a game not for ante that has such a card is
    /// refused before the game begins. Demonic Attorney.
    ///
    /// [CR 407.3]: https://yawgatog.com/resources/magic-rules/#R4073
    pub const ONLY_FOR_ANTE: Ability = Ability {
        of_kind: OfKind::OnlyForAnte,
        zones: ZoneSet::NONE,
        ..Ability::of(AbilityKind::Static)
    };

    /// Whether this is [`Ability::ONLY_FOR_ANTE`].
    pub const fn is_only_for_ante(&self) -> bool {
        matches!(self.of_kind, OfKind::OnlyForAnte)
    }

    /// "As you create your deck, circle [count] of the colors below." ([CR 207.5]): "To circle a
    /// color, the player circles (or otherwise clearly indicates) that color’s symbol. The mana
    /// symbol of each circled color is considered part of that card’s printed rules text (see rule
    /// 613.1) and affects that card’s color identity (see rule 903.4)."
    ///
    /// It works in no zone. The decklist's entry says which colors were marked
    /// ([`crate::DeckEntry`]), so two copies in one deck may differ, and [`crate::Term::deck_colors`]
    /// makes mana of them. A card whose entry marks none has none. Cryptic Spires.
    ///
    /// # Panics
    ///
    /// Unless `count` is one to five.
    ///
    /// [CR 207.5]: https://yawgatog.com/resources/magic-rules/#R2075
    pub const fn deck_colors(count: u8) -> Ability {
        assert!(1 <= count && count <= 5, "there are five colors to mark");
        Ability {
            of_kind: OfKind::DeckColors(count),
            zones: ZoneSet::NONE,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// How many colors [`Ability::deck_colors`] has its player mark.
    pub const fn deck_colors_marked(&self) -> Option<u8> {
        if let OfKind::DeckColors(count) = self.of_kind {
            Some(count)
        } else {
            None
        }
    }

    /// Whether the ability says only what a deck may hold, which nothing reads once a game has
    /// begun.
    pub const fn is_about_decks(&self) -> bool {
        matches!(
            self.of_kind,
            OfKind::AnyNumberInDeck
                | OfKind::UpToInDeck(_)
                | OfKind::OnlyForAnte
                | OfKind::DeckColors(_)
        )
    }

    /// "Companion—Each [card `condition.each` accepts] in your starting deck [passes
    /// `condition.has`]" ([CR 702.139a]): "Companion is a keyword ability that functions
    /// outside the game. It’s written as “Companion—[Condition].” Before the game begins, you
    /// may reveal one card you own from outside the game with a companion ability whose
    /// condition is fulfilled by your starting deck." The ability works in no zone: the rules
    /// read it of the cards outside the game before the game begins.
    ///
    /// [CR 702.139a]: https://yawgatog.com/resources/magic-rules/#R702139a
    pub const fn companion(condition: &'static DeckCondition) -> Ability {
        Ability {
            of_kind: OfKind::Companion(condition),
            zones: ZoneSet::NONE,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "Companion—[Condition]", where the condition is on the starting deck as a whole
    /// ([`DeckRule`]). It is a companion ability as [`Ability::companion`] is.
    pub const fn companion_rule(rule: &'static DeckRule) -> Ability {
        Ability {
            of_kind: OfKind::CompanionRule(rule),
            zones: ZoneSet::NONE,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The condition of a companion ability on the starting deck as a whole
    /// ([`Ability::companion_rule`]).
    pub const fn companion_deck_rule(&self) -> Option<&'static DeckRule> {
        if let OfKind::CompanionRule(rule) = self.of_kind {
            Some(rule)
        } else {
            None
        }
    }

    /// Whether this is a companion ability, whichever kind of condition it has.
    pub const fn is_companion(&self) -> bool {
        matches!(
            self.of_kind,
            OfKind::Companion(_) | OfKind::CompanionRule(_)
        )
    }

    /// The condition of a companion ability on each card of the deck ([`Ability::companion`]).
    pub const fn companion_condition(&self) -> Option<&'static DeckCondition> {
        match self.of_kind {
            OfKind::Companion(condition) => Some(condition),
            OfKind::CompanionRule(_)
            | OfKind::Drafting(_)
            | OfKind::OpeningHand(_)
            | OfKind::Commander(_)
            | OfKind::AnyNumberInDeck
            | OfKind::UpToInDeck(_)
            | OfKind::OnlyForAnte
            | OfKind::DeckColors(_)
            | OfKind::Reconfigure
            | OfKind::None
            | OfKind::CostLessBy(_)
            | OfKind::CostLessIf(_)
            | OfKind::CostLessIfTarget(..)
            | OfKind::Channel(_)
            | OfKind::Cycling
            | OfKind::Keyword(_)
            | OfKind::Trigger(_)
            | OfKind::Layer(_)
            | OfKind::CastWhileSearching
            | OfKind::Escape
            | OfKind::CantSpendMana
            | OfKind::SpendOnlyManaFrom(..)
            | OfKind::SpendOnlyChosenColor
            | OfKind::ActivationLimit(_)
            | OfKind::CastSelfFrom(_)
            | OfKind::CastThisFromGraveyard(_)
            | OfKind::PlaySelfFrom(_)
            | OfKind::Affinity
            | OfKind::Undaunted
            | OfKind::Toxic(_)
            | OfKind::SplitSecond
            | OfKind::Daybound
            | OfKind::Nightbound
            | OfKind::Craft
            | OfKind::StartYourEngines
            | OfKind::Exert(_)
            | OfKind::Firebending
            | OfKind::CastFromGraveyard(..)
            | OfKind::CastFromGraveyardPaying(_)
            | OfKind::PlayFromGraveyardEachType
            | OfKind::PlayFromGraveyard(..)
            | OfKind::BandsWithOther(_)
            | OfKind::SpecialAction
            | OfKind::Splice(_)
            | OfKind::Rebound
            | OfKind::Echo
            | OfKind::KeepsCounters(_)
            | OfKind::Recover
            | OfKind::UnearthExile
            | OfKind::CastSelfUsing(..)
            | OfKind::Replacement(_)
            | OfKind::ManaChange(_)
            | OfKind::Mana(..) => None,
        }
    }
}
