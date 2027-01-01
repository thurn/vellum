//! [`ChosenKind`]: the kinds of value a permanent chooses as it enters.

use crate::prompt::Purpose;

#[cfg(doc)]
use super::Rewrite;

/// The kind of value a permanent chooses as it enters ([`Rewrite::Choose`]): one entry of a
/// catalog, asked in the catalog prompt shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChosenKind {
    /// One of the five colors ([CR 105.4](https://yawgatog.com/resources/magic-rules/#R1054)):
    /// "If a player is asked to choose a color, they must choose one of the five colors."
    Color,
    /// Two different colors, as "As this artifact enters, choose two colors." asks: two
    /// questions, the second without the first answer. The value is the two colors as one
    /// [`ChosenKind::Color`] value, which [`crate::Filter::Chosen`] of a color reads. Only a
    /// permanent that is not a land chooses them as it enters.
    TwoColors,
    /// A color and a creature type, as "As this artifact enters, choose a color and a creature
    /// type." asks: two questions, the color first. The one value holds both, which
    /// [`crate::Bring::SizedTokensOfChosen`] reads. Only a permanent that is not a land chooses
    /// them as it enters.
    ColorAndCreatureType,
    /// One of the five colors, or colorless, as a resolving effect that gives "protection from
    /// colorless or from the color of your choice" asks
    /// ([`crate::Protection::ColorlessOrChosenColor`]). Its last value is colorless, a set of no
    /// colors. No permanent chooses one as it enters.
    ColorOrColorless,
    /// Artifacts, or one of the five colors, as a resolving effect that gives "protection from
    /// artifacts or from the color of your choice" asks
    /// ([`crate::Protection::ArtifactOrChosenColor`]). Its last value is artifacts. No permanent
    /// chooses one as it enters.
    ArtifactOrColor,
    /// A creature type ([CR 205.3e](https://yawgatog.com/resources/magic-rules/#R2053e)): "If
    /// an effect instructs a player to choose a subtype, that player must choose one, and
    /// only one, existing subtype".
    CreatureType,
    /// A planeswalker type, as "As this enchantment enters, choose a planeswalker type." asks (see
    /// CR 205.3e). [CR 205.3j]: "Planeswalkers have their own unique set of subtypes; these
    /// subtypes are called planeswalker types."
    ///
    /// [CR 205.3j]: https://yawgatog.com/resources/magic-rules/#R2053j
    PlaneswalkerType,
    /// A card name ([CR 201.4](https://yawgatog.com/resources/magic-rules/#R2014)): "If an
    /// effect instructs a player to choose a card name, the player must choose the name of a
    /// card in the Oracle card reference."
    CardName,
    /// A color word or a basic land type, as a text-changing effect names them
    /// ([`crate::TextWord`]): "replacing all instances of one color word with another or one
    /// basic land type with another". No permanent chooses one as it enters.
    Word,
    /// A player, as Stuffy Doll's "As this creature enters, choose a player." and True-Name
    /// Nemesis's "choose a player" are. Every player in the game is offered, in turn order
    /// from the one who chooses.
    Player,
    /// An opponent, as Nyxathid's "As this creature enters, choose an opponent." A player
    /// choice among fewer options: the chooser's opponents
    /// ([CR 102.2](https://yawgatog.com/resources/magic-rules/#R1022)): "In a two-player
    /// game, a player's opponent is the other player." It asks nothing in a two-player game,
    /// where only one opponent can be chosen.
    Opponent,
    /// Two different players, as Sower of Discord's "As this creature enters, choose two players."
    /// Every player in the game is offered, the chooser too, and a second question leaves out the
    /// first answer. It asks nothing where the game has only two players. The one value holds both,
    /// which [`crate::Players::OneOfChosen`] and [`crate::Players::OtherChosen`] read. Only a
    /// permanent that is not a land chooses them as it enters.
    TwoPlayers,
    /// A basic land type, as Convincing Mirage's "As this Aura enters, choose a basic land
    /// type." ([CR 205.3i](https://yawgatog.com/resources/magic-rules/#R2053i)): "Of that
    /// list, Forest, Island, Mountain, Plains, and Swamp are the basic land types."
    BasicLandType,
    /// "Choose a nonbasic land type." A land subtype other than the five basic land types
    /// (see [CR 205.3e], [CR 205.3i]).
    ///
    /// [CR 205.3e]: https://yawgatog.com/resources/magic-rules/#R2053e
    /// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
    NonbasicLandType,
    /// A card type, as Fertile Imagination's "Choose a card type."
    /// ([CR 205.2a](https://yawgatog.com/resources/magic-rules/#R2052a)): "The card types are
    /// artifact, battle, conspiracy, creature, dungeon, enchantment, instant, kindred, land,
    /// phenomenon, plane, planeswalker, scheme, sorcery, and vanguard." Only the nine a game
    /// can contain are offered.
    CardType,
    /// Odd or even, as Mutinous Massacre's "Choose odd or even." asks of mana values
    /// ([CR 202.3]): "The mana value of an object is a number equal to the total amount of mana
    /// in its mana cost, regardless of color." Zero is even.
    ///
    /// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
    Parity,
    /// “Left or right”: a direction around the table, which a resolving ability writes on its source
    /// ([`crate::Effect::LinkChosen`]) in place of the earlier one, and
    /// [`crate::SeatDirection::Chosen`] reads as “the last chosen direction”. No permanent chooses
    /// one as it enters.
    Direction,
    /// One of the anchor words the entering face lists ([`crate::Face::anchors`]), as Hollowmurk
    /// Siege's "As this enchantment enters, choose Sultai or Abzan." The permanent then has only
    /// the abilities marked with that word ([`crate::Ability::anchored`]; see [CR 614.12c]).
    ///
    /// [CR 614.12c]: https://yawgatog.com/resources/magic-rules/#R61412c
    Anchor,
    /// One of the words the entering face lists ([`crate::Face::anchors`]) for each player, as
    /// Archangel of Strife's "As this creature enters, each player chooses war or peace." The
    /// players choose in turn order from the active player, and each sees what those before them
    /// chose (see CR 101.4). The permanent remembers who chose which word, which
    /// [`crate::Players::WhoChose`] reads. The words mark no ability. Only a permanent that is not a
    /// land asks for them as it enters.
    WordOfEach,
    /// A whole number from `min` through `max` inclusive, chosen as a spell or ability resolves
    /// ([CR 608.2d]) or as a permanent enters ([CR 614.12a]).
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    Number { min: u8, max: u8 },
    /// One or two keyword abilities, as "As Rick enters, choose two abilities from among first
    /// strike, vigilance, and lifelink." asks ([`crate::Rewrite::ChooseKeywords`]). The
    /// permanent keeps them as one value, which a static ability gives with
    /// [`crate::Modification::Chosen`].
    Keywords,
    /// A land type, basic or not, as Traveler's Cloak's "As this Aura enters, choose a land
    /// type." ([CR 205.3i](https://yawgatog.com/resources/magic-rules/#R2053i)): "Lands have
    /// their own unique set of subtypes; these subtypes are called land types."
    LandType,
    /// The second of two different basic land types, as Illusionary Terrain's "As this enchantment
    /// enters, choose two basic land types." asks: two questions, the second without the first
    /// answer. The permanent keeps the first as its [`ChosenKind::BasicLandType`], which
    /// [`crate::Filter::Chosen`] reads ("of the first chosen type"), and the second as this kind,
    /// which [`crate::Modification::Chosen`] gives ("are the second chosen type"). Only a
    /// permanent that is not a land chooses them as it enters.
    SecondBasicLandType,
}

impl ChosenKind {
    /// Any byte-sized chosen number, used as the canonical kind of a chosen number when
    /// comparing kinds or mapping from [`Purpose::ChooseNumber`].
    pub const ANY_NUMBER: ChosenKind = ChosenKind::Number {
        min: 0,
        max: u8::MAX,
    };

    /// "Choose a number", with no bounds printed, of a mana value, power or toughness: 0 through 20. The rules let a
    /// player choose any whole number. No card has a mana value above 16, so past that only a
    /// spell with {X} in its cost could match, and a longer list would only make the question
    /// harder to answer.
    pub const A_NUMBER: ChosenKind = ChosenKind::Number { min: 0, max: 20 };

    /// The purpose the choice is asked with.
    pub const fn purpose(self) -> Purpose {
        match self {
            ChosenKind::Color | ChosenKind::TwoColors | ChosenKind::ColorAndCreatureType => {
                Purpose::Color
            }
            ChosenKind::ColorOrColorless => Purpose::ColorOrColorless,
            ChosenKind::ArtifactOrColor => Purpose::ArtifactOrColor,
            ChosenKind::CreatureType => Purpose::CreatureType,
            ChosenKind::PlaneswalkerType => Purpose::PlaneswalkerType,
            ChosenKind::CardName => Purpose::CardName,
            ChosenKind::Word => Purpose::ReplaceWord,
            ChosenKind::Player | ChosenKind::Opponent | ChosenKind::TwoPlayers => {
                Purpose::ChoosePlayer
            }
            ChosenKind::BasicLandType | ChosenKind::SecondBasicLandType => Purpose::BasicLandType,
            ChosenKind::NonbasicLandType => Purpose::NonbasicLandType,
            ChosenKind::CardType => Purpose::CardType,
            ChosenKind::Parity => Purpose::Parity,
            ChosenKind::Direction => Purpose::Direction,
            ChosenKind::Anchor | ChosenKind::WordOfEach => Purpose::Anchor,
            ChosenKind::Number { .. } => Purpose::ChooseNumber,
            ChosenKind::Keywords => Purpose::ChooseKeyword,
            ChosenKind::LandType => Purpose::LandType,
        }
    }

    /// The kind a question with `purpose` asks for, if it asks for a chosen value.
    pub const fn of_purpose(purpose: Purpose) -> Option<ChosenKind> {
        match purpose {
            Purpose::Color | Purpose::ManaColor => Some(ChosenKind::Color),
            Purpose::ColorOrColorless => Some(ChosenKind::ColorOrColorless),
            Purpose::ArtifactOrColor => Some(ChosenKind::ArtifactOrColor),
            Purpose::CreatureType | Purpose::ReplaceCreatureType | Purpose::NewCreatureType => {
                Some(ChosenKind::CreatureType)
            }
            Purpose::PlaneswalkerType => Some(ChosenKind::PlaneswalkerType),
            Purpose::CardName | Purpose::CardNameOfKind => Some(ChosenKind::CardName),
            Purpose::ReplaceWord | Purpose::NewWord => Some(ChosenKind::Word),
            // An opponent is a player chosen among fewer options.
            Purpose::ChoosePlayer => Some(ChosenKind::Player),
            Purpose::BasicLandType => Some(ChosenKind::BasicLandType),
            Purpose::NonbasicLandType => Some(ChosenKind::NonbasicLandType),
            Purpose::LandType => Some(ChosenKind::LandType),
            Purpose::CardType => Some(ChosenKind::CardType),
            Purpose::Parity => Some(ChosenKind::Parity),
            Purpose::Direction => Some(ChosenKind::Direction),
            Purpose::Anchor => Some(ChosenKind::Anchor),
            Purpose::ChooseNumber => Some(ChosenKind::ANY_NUMBER),
            Purpose::Priority
            | Purpose::KeepTapped
            | Purpose::Proliferate
            | Purpose::TimeTravel
            | Purpose::BidLife
            | Purpose::CommandZone
            | Purpose::Learn
            | Purpose::SearchZone
            | Purpose::Door
            | Purpose::OneOf
            | Purpose::ChooseAttachment
            | Purpose::PlayPermission
            | Purpose::ReadAhead
            | Purpose::DigAlternate
            | Purpose::Separate
            | Purpose::ChoosePile
            | Purpose::ExiledPiles
            | Purpose::Throw
            | Purpose::SeparateRevealed
            | Purpose::BlockerPile
            | Purpose::ChooseRevealedPile
            | Purpose::Fabricate
            | Purpose::Endure
            | Purpose::PutOrRemoveCounter
            | Purpose::Pair
            | Purpose::TapCost
            | Purpose::TapX
            | Purpose::UntapCost
            | Purpose::UnlessDiscardsAtRandom
            | Purpose::UnlessMills
            | Purpose::TapAnyNumber
            | Purpose::ChooseKeyword
            | Purpose::MaySacrifice
            | Purpose::Repeat
            | Purpose::Target
            | Purpose::Retarget
            | Purpose::ChangeTarget
            | Purpose::RingBearer
            | Purpose::Choose
            | Purpose::EnterAsCopy
            | Purpose::Form
            | Purpose::Enchant
            | Purpose::Attach
            | Purpose::Discard
            | Purpose::Cleanup
            | Purpose::PutOnBottom
            | Purpose::LegendRule
            | Purpose::Look
            | Purpose::Search
            | Purpose::SearchPair
            | Purpose::SearchDifferentNames
            | Purpose::SearchDifferentPowers
            | Purpose::KeepByPower
            | Purpose::SacrificeByPower
            | Purpose::ChooseSheets
            | Purpose::RerollDice
            | Purpose::StickerObject
            | Purpose::ChooseSticker
            | Purpose::NamePosition
            | Purpose::KeepStickers
            | Purpose::OfferToUse
            | Purpose::ChooseLetter
            | Purpose::KeepUpTo
            | Purpose::KeepExactly
            | Purpose::EmpowerJace
            | Purpose::Untap
            | Purpose::ManifestDread
            | Purpose::ExileCost
            | Purpose::ExileOtherCost
            | Purpose::Process
            | Purpose::ReturnToHandCost
            | Purpose::CombatDamage
            | Purpose::AssignAsUnblocked
            | Purpose::AssignDivided
            | Purpose::AssignToDefender
            | Purpose::TriggerOrder
            | Purpose::Scry
            | Purpose::Surveil
            | Purpose::Arrange
            | Purpose::PutBack
            | Purpose::May
            | Purpose::MaySearch
            | Purpose::MayDraw
            | Purpose::MayShuffle
            | Purpose::MayVoteAgain
            | Purpose::MayExchangeLife
            | Purpose::MayDamage
            | Purpose::MayPrevent
            | Purpose::MayTakeDamage
            | Purpose::DamageShare
            | Purpose::Room
            | Purpose::Dungeon
            | Purpose::Move
            | Purpose::Fateseal
            | Purpose::TopOrBottom
            | Purpose::Mutate
            | Purpose::RevealFirstDraw
            | Purpose::Miracle
            | Purpose::Explore
            | Purpose::SkipStep
            | Purpose::SpendAnyType
            | Purpose::ChooseLandOrNonland
            | Purpose::GuessTopCardKind
            | Purpose::GuessCardInHand
            | Purpose::MayRevealHand
            | Purpose::FlipAgain
            | Purpose::KeepFlip
            | Purpose::IgnoreDie
            | Purpose::DieModifier
            | Purpose::AdjustDie
            | Purpose::DieDirection
            | Purpose::RerollStoredDice
            | Purpose::ExchangeDie
            | Purpose::ExchangeBaseStat
            | Purpose::GuessManaValue
            | Purpose::Vote
            | Purpose::Sector
            | Purpose::DamageSource
            | Purpose::PayCounters
            | Purpose::RemoveCounters
            | Purpose::PayAnyCounters
            | Purpose::PayAnyLife
            | Purpose::PayUpTo
            | Purpose::PutCounters
            | Purpose::RemoveCounterKind
            | Purpose::AddCounterKind
            | Purpose::PutCounterOn
            | Purpose::CreateTokenKind
            | Purpose::CardToCopy
            | Purpose::MayPay
            | Purpose::UnlessPays
            | Purpose::UnlessPaysLife
            | Purpose::PayLife
            | Purpose::X
            | Purpose::PlayOrDraw
            | Purpose::Mulligan
            | Purpose::CastOffer
            | Purpose::CastEncodedCopy
            | Purpose::EncodeCreature
            | Purpose::Act
            | Purpose::DivideDamage
            | Purpose::DistributeCounters
            | Purpose::Mana
            | Purpose::Crew
            | Purpose::Saddle
            | Purpose::Station
            | Purpose::AttachWhich
            | Purpose::AttachTo
            | Purpose::ChooseOfColor
            | Purpose::Waterbend
            | Purpose::Convoke
            | Purpose::Improvise
            | Purpose::Delve
            | Purpose::Attack
            | Purpose::Block
            | Purpose::EnterOrder
            | Purpose::PileOrder
            | Purpose::CopyOrder
            | Purpose::CopyTargetOrder
            | Purpose::Replace
            | Purpose::Wish
            | Purpose::Companion
            | Purpose::OpeningHand
            | Purpose::Modes
            | Purpose::Sacrifice
            | Purpose::SacrificeOrDiscard
            | Purpose::PhyrexianCost
            | Purpose::Replicate
            | Purpose::PayMoreForCounters
            | Purpose::RepeatedCost
            | Purpose::RemoveCountersForReduction
            | Purpose::Multikicker
            | Purpose::Squad
            | Purpose::Amplify
            | Purpose::RevealAsEnters
            | Purpose::RevealForMana
            | Purpose::Tribute
            | Purpose::Splice
            | Purpose::Madness
            | Purpose::Exert
            | Purpose::Enlist
            | Purpose::AttachEach
            | Purpose::RemoveCounterEach
            | Purpose::EntryCounter
            | Purpose::Riot
            | Purpose::Graft
            | Purpose::Fight
            | Purpose::KeepByType
            | Purpose::TakeByType
            | Purpose::TakeByCastType
            | Purpose::Blight
            | Purpose::Behold
            | Purpose::RemoveCountersAmong
            | Purpose::CostChoice
            | Purpose::Forage
            | Purpose::ForageCost
            | Purpose::AssistHelper
            | Purpose::AssistPay
            | Purpose::MayPayEither => None,
        }
    }
}
