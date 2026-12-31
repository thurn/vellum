//! Which cards outside the battlefield a static ability's count can read: those in graveyards,
//! those in hands, and those you own in exile.
//!
//! Implements: none. Classifies the object sets supported by the layer evaluator.

use vellum_card::{
    Amount, Comparison, Condition, Filter, Modification, Objects, Players, Stat, Zone,
};

/// The graveyards a static ability can count cards or card types in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraveyardScope {
    All,
    Controller,
    /// Those of every opponent of the ability's controller together: "the number of cards in your
    /// opponents' graveyards".
    Opponents,
    /// The graveyard of the controller of the permanent the source is attached to: "its
    /// controller's graveyard" on an Aura or Equipment.
    AttachedController,
    /// "In the chosen player's graveyard": the player that the permanent with the ability chose as
    /// it entered. Nobody's off the battlefield, or on a permanent that chose nobody.
    Chosen,
}

impl GraveyardScope {
    /// Whether the amount names all graveyards, the ability's controller's graveyard, those of
    /// that player's opponents, or the graveyard of the attached permanent's controller or of the
    /// chosen player.
    pub fn of(objects: &Objects) -> Option<Self> {
        match objects {
            Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Any,
            }
            | Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::EachPlayer,
                filter: Filter::Any,
            } => Some(Self::All),
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter: Filter::Any,
            } => Some(Self::Controller),
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::EachOpponent,
                filter: Filter::Any,
            } => Some(Self::Opponents),
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::ControllerOf(Objects::AttachedTo),
                filter: Filter::Any,
            } => Some(Self::AttachedController),
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::Chosen,
                filter: Filter::Any,
            } => Some(Self::Chosen),
            Objects::This
            | Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::CreatedThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::AttachedToOf(_)
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_) => None,
        }
    }
}

/// The graveyards and the filter of "the number of [cards] in your graveyard", "in your
/// opponents' graveyards", "in its controller's graveyard" (for an attached permanent) or "in all
/// graveyards", if the layers can count those cards: a filter built only from what is printed on a
/// card ([`reads_printed`]).
pub fn graveyard_cards(objects: &Objects) -> Option<(GraveyardScope, Filter)> {
    let (scope, filter) = if let Objects::All {
        zone: Zone::Graveyard,
        filter,
    }
    | Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: Players::EachPlayer,
        filter,
    } = objects
    {
        (GraveyardScope::All, *filter)
    } else if let Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: Players::You,
        filter,
    } = objects
    {
        (GraveyardScope::Controller, *filter)
    } else if let Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: Players::EachOpponent,
        filter,
    } = objects
    {
        (GraveyardScope::Opponents, *filter)
    } else if let Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: Players::ControllerOf(Objects::AttachedTo),
        filter,
    } = objects
    {
        (GraveyardScope::AttachedController, *filter)
    } else if let Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: Players::Chosen,
        filter,
    } = objects
    {
        (GraveyardScope::Chosen, *filter)
    } else {
        return None;
    };
    reads_printed(filter).then_some((scope, filter))
}

/// The same of "the number of other [cards] in your graveyard": those cards without the one that
/// has the ability, which may be in that graveyard itself, since an ability that defines its
/// power works in every zone (see CR 604.3).
pub fn other_graveyard_cards(objects: &Objects) -> Option<(GraveyardScope, Filter)> {
    if let Objects::Other(cards) = objects {
        graveyard_cards(cards)
    } else {
        None
    }
}

/// The graveyards and the filter of "the greatest power among [cards] in your graveyard", if
/// `amount` is that and the layers can find those cards ([`graveyard_cards`]).
pub fn greatest_graveyard_power(amount: &Amount) -> Option<(GraveyardScope, Filter)> {
    if let Amount::Greatest(Stat::Power, objects) = amount {
        graveyard_cards(objects)
    } else {
        None
    }
}

/// The graveyards counted by how many cards of a kind are in each: "for each graveyard with seven
/// or more cards in it" ([`graveyards_with`]).
#[derive(Clone, Copy, Debug)]
pub struct CountedGraveyards {
    /// Whose graveyards are counted.
    pub scope: GraveyardScope,
    /// Which cards in each graveyard are compared with `size`.
    pub filter: Filter,
    pub comparison: Comparison,
    pub size: u8,
}

/// The graveyards that `amount` counts, if it is [`Amount::PlayersWho`] of the number of cards in
/// each player's graveyard and the layers can find those cards ([`graveyard_cards`]).
pub fn graveyards_with(amount: &Amount) -> Option<CountedGraveyards> {
    let Amount::PlayersWho(
        players @ (Players::EachPlayer | Players::EachOpponent),
        Condition::Compare(Amount::Count(cards), comparison, Amount::Fixed(size)),
    ) = amount
    else {
        return None;
    };
    let Some((GraveyardScope::Controller, filter)) = graveyard_cards(cards) else {
        return None;
    };
    let scope = if *players == Players::EachPlayer {
        GraveyardScope::All
    } else {
        GraveyardScope::Opponents
    };
    Some(CountedGraveyards {
        scope,
        filter,
        comparison: *comparison,
        size: *size,
    })
}

/// Whether `amount`, which `modification` reads, is reckoned from the greatest power among cards in
/// graveyards ([`greatest_graveyard_power`]) without only adding to a power: a card there whose own
/// power were read off the powers there would read itself.
pub(super) fn reads_own_power(modification: &Modification, amount: &Amount) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        if let vellum_card::Node::Amount(amount) = node {
            found |= greatest_graveyard_power(amount).is_some();
        }
    });
    found && !matches!(modification, Modification::ModifyPtBy { .. })
}

/// The hands a static ability can count the cards in. How many cards a hand has is public, so
/// the count asks nothing about them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandScope {
    /// "The total number of cards in all players' hands".
    All,
    /// "The number of cards in your hand".
    Controller,
    /// Those of every opponent of the ability's controller together: "the number of cards in
    /// your opponents' hands".
    Opponents,
    /// "The number of cards in the chosen player's hand": the player the permanent with the
    /// ability chose, so nobody's off the battlefield.
    Chosen,
    /// "The number of cards in its controller's hand" on an Aura or Equipment: the hand of the
    /// controller of the permanent the source is attached to.
    AttachedController,
}

impl HandScope {
    /// The hands `objects` names, if it is every card in them and the layers can count it.
    pub const fn of(objects: &Objects) -> Option<Self> {
        if let Objects::All {
            zone: Zone::Hand,
            filter: Filter::Any,
        } = objects
        {
            return Some(Self::All);
        }
        let Objects::InZoneOf {
            zone: Zone::Hand,
            players,
            filter: Filter::Any,
        } = objects
        else {
            return None;
        };
        if matches!(players, Players::You) {
            Some(Self::Controller)
        } else if matches!(players, Players::EachOpponent) {
            Some(Self::Opponents)
        } else if matches!(players, Players::EachPlayer) {
            Some(Self::All)
        } else if matches!(players, Players::Chosen) {
            Some(Self::Chosen)
        } else if matches!(players, Players::ControllerOf(Objects::AttachedTo)) {
            Some(Self::AttachedController)
        } else {
            None
        }
    }
}

/// Whether `amount` is the most cards in the hand of any one opponent of the ability's controller:
/// "the number of cards in the hand of the opponent with the most cards in hand". It is public, as
/// the number of cards in every hand is ([`State::most_cards_in_an_opponents_hand`]).
///
/// [`State::most_cards_in_an_opponents_hand`]: crate::State::most_cards_in_an_opponents_hand
pub const fn most_in_an_opponents_hand(amount: &Amount) -> bool {
    matches!(
        amount,
        Amount::Most(
            Players::EachOpponent,
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter: Filter::Any,
            }),
        )
    )
}

/// The quality of the cards you own in exile that `objects` names, if a static ability can count
/// them: [`Filter::Any`] for "cards you own in exile", and an [`owned_quality`] for "cards with
/// flashback you own in exile". Cards exiled face down are among the first, since their owner is
/// known whatever their characteristics, and never among the second.
pub fn exiled_you_own(objects: &Objects) -> Option<Filter> {
    if let Objects::All {
        zone: Zone::Exile,
        filter,
    } = objects
    {
        if matches!(filter, Filter::Owned(Players::You)) {
            Some(Filter::Any)
        } else {
            owned_quality(*filter)
        }
    } else {
        None
    }
}

/// Whose cards in exile `objects` names, if a static ability's condition can count them, and their
/// quality: yours as [`exiled_you_own`] reads them, or every card your opponents own together,
/// face-down ones included: "as long as an opponent owns a card in exile".
pub fn exiled_owned(objects: &Objects) -> Option<(Players, Filter)> {
    if matches!(
        objects,
        Objects::All {
            zone: Zone::Exile,
            filter: Filter::Owned(Players::EachOpponent),
        }
    ) {
        Some((Players::EachOpponent, Filter::Any))
    } else {
        exiled_you_own(objects).map(|quality| (Players::You, quality))
    }
}

/// The quality of "cards you own in exile" that a static ability counts, such as "a card in exile
/// that has an Adventure": what `filter`, read over exile, asks beside "you own", if the card alone
/// answers it ([`reads_printed`]). Flashback is one in exile only, because an effect can give it to
/// a card in a graveyard, where the printed card would be the wrong answer. A negated quality is
/// refused, because a card exiled face down "has no characteristics" (see [CR 406.3a]) and the
/// count leaves every such card out.
///
/// [CR 406.3a]: https://yawgatog.com/resources/magic-rules/#R4063a
pub fn owned_quality(filter: Filter) -> Option<Filter> {
    if let Filter::All(
        [Filter::Owned(Players::You), quality] | [quality, Filter::Owned(Players::You)],
    ) = filter
        && !matches!(quality, Filter::Any)
        && (matches!(quality, Filter::HasFlashback)
            || reads_printed(*quality) && !negates(*quality))
    {
        Some(*quality)
    } else {
        None
    }
}

/// Whether `filter`, one that [`reads_printed`] accepts, negates a part of itself.
fn negates(filter: Filter) -> bool {
    if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        filters.iter().any(|&part| negates(part))
    } else {
        matches!(filter, Filter::Not(_))
    }
}

/// Whether `filter` asks only for card types, supertypes, subtypes and colors, which the layers read
/// of a card in a graveyard or in exile from its own type line and mana cost, where it has no layer results, and
/// for its name, an Adventure or a cycling ability, which are on the card itself. No effect gives cycling to a
/// card in either zone: the card table refuses one that would.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub fn reads_printed(filter: Filter) -> bool {
    match filter {
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::ColorWords(_)
        | Filter::Historic
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::HasCycling
        | Filter::DoubleFaced
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::SubtypeWord(_) => true,
        Filter::Not(filter) => reads_printed(*filter),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().all(|&filter| reads_printed(filter))
        }
        Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::InZone(_) => false,
    }
}
