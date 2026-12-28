//! Tracks references that an earlier instruction in the resolution could have moved.

use crate::PerPlayer;
use crate::continuous::Duration;
use crate::effect::{Amount, Effect, Found, Objects, Players, PutTo, Quality, Revealed};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{ByType, PutOnto, TargetKind, TargetSpec, TransformedAttached};

use super::{Checked, Malformed};

/// A private pick from a hidden zone: optional from a hand, library, or the caster's hand and
/// graveyard, or mandatory from a hand with no filter quality (since hand size is public).
pub(super) const fn hidden_choice(objects: Objects, optional: bool) -> bool {
    if !optional {
        return matches!(
            objects,
            Objects::InZoneOf {
                zone: Zone::Hand,
                filter: Filter::Any,
                ..
            }
        );
    }
    matches!(
        objects,
        Objects::InZoneOf {
            zone: Zone::Hand | Zone::Library,
            ..
        } | Objects::LookedAt
            | Objects::Matching(Objects::LookedAt, _)
            | Objects::And(
                Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: Players::You,
                    ..
                },
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: Players::You,
                    ..
                },
            )
    )
}

/// The objects an instruction sets out to move from where they are, if it names them: a new object
/// once it has ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)): "An object that
/// moves from one zone to another becomes a new object with no memory of, or relation to, its
/// previous existence."
#[allow(clippy::too_many_lines)] // One exhaustive match, a line per instruction that moves nothing.
const fn moved_by(effect: &Effect) -> Option<&Objects> {
    match effect {
        Effect::Counter(objects)
        | Effect::OnStack(
            crate::StackEffect::CounterThenMayCopy { spell: objects, .. }
            | crate::StackEffect::CounterToLibraryEnd(objects),
        )
        | Effect::CounterInto {
            spells: objects, ..
        }
        | Effect::Destroy { objects, .. }
        | Effect::Keyword(crate::KeywordEffect::DestroyThenDamageByPower { objects, .. })
        | Effect::Exile(objects)
        | Effect::Airbend(objects)
        | Effect::Assimilate(objects)
        | Effect::DiscardCards(objects)
        | Effect::ExileUntilThisLeaves(objects)
        | Effect::ExileLinked(objects)
        | Effect::Sacrifice(objects)
        | Effect::ReturnToHand(objects)
        | Effect::PutIntoGraveyard(objects)
        | Effect::ReturnToBattlefield(objects)
        | Effect::Choice(
            crate::ChoiceEffect::ReturnEitherFace(objects)
            | crate::ChoiceEffect::ReturnOneOf { among: objects, .. },
        )
        | Effect::PutOntoBattlefield(PutOnto { objects, .. })
        | Effect::PutOntoAttached {
            put: PutOnto { objects, .. },
            ..
        }
        | Effect::ReturnTransformed { cards: objects, .. }
        | Effect::ReturnFlipped(objects)
        | Effect::ReturnTransformedAttached(TransformedAttached { cards: objects, .. })
        | Effect::PutIntoLibrary { objects, .. }
        | Effect::Manifest(crate::Manifest { cards: objects, .. })
        | Effect::ShuffleInto { cards: objects, .. }
        | Effect::ShuffleTogether { cards: objects, .. } => Some(objects),
        Effect::Bring(bring) => bring.moves(),
        // Meld exiles this object, and an unpaid cumulative upkeep sacrifices it.
        Effect::Meld(_) | Effect::MeldAttacking(_) | Effect::CumulativeUpkeep => {
            Some(&Objects::This)
        }
        // Ward, unpaid, counters the spell or ability that targeted.
        Effect::OnStack(crate::StackEffect::Ward) => Some(&Objects::TriggeredOn),
        // None of these moves anything. A spell to be plotted moves only as it resolves.
        Effect::OnStack(
            crate::StackEffect::ChangeTargets { .. }
            | crate::StackEffect::GainControl { .. }
            | crate::StackEffect::GainsRebound(_)
            | crate::StackEffect::PlotAsResolves(_)
            | crate::StackEffect::ExileAndReturnAtEndStep(_)
            | crate::StackEffect::DoubleX(_)
            | crate::StackEffect::CounterOpponentsUnlessPaid(_)
            | crate::StackEffect::CopyTargeting { .. }
            | crate::StackEffect::CopyForEachLegal { .. }
            | crate::StackEffect::CopyForEachPermanentOrPlayer(_)
            | crate::StackEffect::ExileOtherSpellsAndCounterAbilities,
        )
        | Effect::Sequence(_)
        | Effect::RollDie(crate::Roll { .. })
        | Effect::RollAgain
        | Effect::If { .. }
        | Effect::May { .. }
        | Effect::Unless { .. }
        | Effect::UnlessAny { .. }
        | Effect::EachMayPay { .. }
        | Effect::ForEachPlayer { .. }
        | Effect::ForLinkedPlayer(_)
        | Effect::ForEachObject { .. }
        | Effect::ForEachColor(_)
        | Effect::WithSavedCount(..)
        | Effect::OneOf(_)
        | Effect::Repeat { .. }
        | Effect::Choose { .. }
        | Effect::ChooseCards { .. }
        | Effect::KeepByPowerSacrificeRest { .. }
        | Effect::KeepUpToSacrificeRest { .. }
        | Effect::KeepAndSacrificeRest { .. }
        | Effect::KeepByTypeSacrificeRest { .. }
        | Effect::KeepByTypeDestroyRest { .. }
        | Effect::SacrificeChosen { .. }
        | Effect::ChooseAtRandom(_)
        | Effect::ChooseRandomUpTo { .. }
        | Effect::ChooseFor(_)
        | Effect::Transform(_)
        | Effect::Flip(_)
        | Effect::BecomeBlocked(_)
        | Effect::TurnFaceUp(_)
        | Effect::TurnFaceDown(_)
        | Effect::Doors { .. }
        | Effect::Reveal(_)
        | Effect::RevealUntil { .. }
        | Effect::RevealUntilCounted { .. }
        | Effect::LookAt { .. }
        | Effect::ChooseValue { .. }
        | Effect::Choice(_)
        | Effect::CopySpell { .. }
        | Effect::Regenerate(_)
        | Effect::Tap(_)
        | Effect::Untap(_)
        | Effect::SkipNextUntap(_)
        | Effect::Unattach(_)
        | Effect::ReattachAura { .. }
        | Effect::ExiledInstead { .. }
        | Effect::PhaseOut(_)
        | Effect::PhaseOutUntilThisLeaves(_)
        | Effect::Goad(_)
        | Effect::SetPrepared { .. }
        | Effect::PutBack { .. }
        | Effect::PutAnyOnBottom { .. }
        | Effect::ExchangeZones(_)
        | Effect::Dig { .. }
        | Effect::ExileUntil { .. }
        | Effect::Fateseal { .. }
        | Effect::Wish { .. }
        | Effect::Search { .. }
        | Effect::SearchZones { .. }
        | Effect::Draw { .. }
        | Effect::Discard { .. }
        | Effect::DiscardUpTo { .. }
        | Effect::DiscardAtRandom { .. }
        | Effect::Mill { .. }
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore(_)
        | Effect::Discover { .. }
        | Effect::Keyword(_)
        | Effect::ManifestDread(_)
        | Effect::Amass { .. }
        | Effect::Subgame
        | Effect::FlipCoin(_)
        | Effect::Throw(_)
        | Effect::DealDamage { .. }
        | Effect::DealDamageExcess { .. }
        | Effect::DealDamageUnpreventable { .. }
        | Effect::PreventDamage { .. }
        | Effect::GainLife { .. }
        | Effect::LoseLife { .. }
        | Effect::LoseLifeUnlessEach { .. }
        | Effect::SetLife { .. }
        | Effect::CreateTokens { .. }
        | Effect::CreateTokensTogether(..)
        | Effect::CreateSizedTokens(_)
        | Effect::CreateTokensWithCounters(_)
        | Effect::CreateTokensBlocking(_)
        | Effect::CreateCopies { .. }
        | Effect::BecomeCopy { .. }
        | Effect::Mutate(_)
        | Effect::AddCounters { .. }
        | Effect::AddCounterOfChoice { .. }
        | Effect::AddRandomMissingCounter { .. }
        | Effect::Earthbend { .. }
        | Effect::AddPlayerCounters { .. }
        | Effect::DistributeCounters { .. }
        | Effect::DistributeCountersBy { .. }
        | Effect::MayPayAnyLife { .. }
        | Effect::MayPayUpTo { .. }
        | Effect::MayPayAnyTimes { .. }
        | Effect::MayPayBoundedX { .. }
        | Effect::MayPayAnyCounters { .. }
        | Effect::MayPay { .. }
        | Effect::RemoveCounters { .. }
        | Effect::RemovePlayerCounters { .. }
        | Effect::RemoveAllCounters(_)
        | Effect::RemoveAllCountersFrom(_)
        | Effect::DoubleCounters { .. }
        | Effect::MoveCounter { .. }
        | Effect::MoveOneOfEachMissingCounter { .. }
        | Effect::MoveSomeCounters { .. }
        | Effect::PutCountersOf { .. }
        | Effect::AddCountersToBoth { .. }
        | Effect::AddCounterKinds { .. }
        | Effect::PutOneOfEachTriggeredCounterKind(_)
        | Effect::AddCountersUpTo { .. }
        | Effect::EntersWithAdditional { .. }
        | Effect::Monstrosity(_)
        | Effect::Adapt(_)
        | Effect::MarkAbilityUsed
        | Effect::ItBecomes(_)
        | Effect::Proliferate
        | Effect::AddMana { .. }
        | Effect::AddManaOfKind { .. }
        | Effect::AddManaKept { .. }
        | Effect::AddManaKeptRestricted { .. }
        | Effect::AddManaInAnyCombination { .. }
        | Effect::AddRestrictedManaInAnyCombination { .. }
        | Effect::AddManaInAnyCombinationOf(_)
        | Effect::AddManaKeptInColors(_)
        | Effect::AddManaOfOneColor { .. }
        | Effect::AddManaTwoColors(_)
        | Effect::AddProduct { .. }
        | Effect::Modify { .. }
        | Effect::ModifyByChoice(_)
        | Effect::ChangeText { .. }
        | Effect::NoteLifeTotal(_)
        | Effect::LinkPlayer(_)
        | Effect::NoteLifeLost
        | Effect::GainLinkedLife
        | Effect::ExchangeLife { .. }
        | Effect::ExchangeLifeAndPower { .. }
        | Effect::ExchangeLifeAndToughness { .. }
        | Effect::ExchangeLifeBetween(_)
        | Effect::ExchangeControl(..)
        | Effect::DealDamageSplit { .. }
        | Effect::DamageTargetAndCreatures { .. }
        | Effect::DealDamageToPlayerOrPlaneswalker { .. }
        | Effect::DealDamageFromExcess { .. }
        | Effect::DealDamageFrom { .. }
        | Effect::Fight(..)
        | Effect::MutualDamage { .. }
        | Effect::DealDamageToThemselves(_)
        | Effect::DealDamageByEach { .. }
        | Effect::Attach { .. }
        | Effect::EquipPlaneswalker(_)
        | Effect::ChangeRule { .. }
        | Effect::ReplaceDamage { .. }
        | Effect::ReplaceUntil { .. }
        | Effect::ReplaceNextDraw { .. }
        | Effect::ChangeMana { .. }
        | Effect::GainGraveyardCast { .. }
        | Effect::GrantCardAbility(_)
        | Effect::PermitCast { .. }
        | Effect::PermitCastFreeFor { .. }
        | Effect::MayCast { .. }
        | Effect::MayCastUpTo { .. }
        | Effect::UntapUpTo { .. }
        | Effect::Delay { .. }
        | Effect::GrantTrigger { .. }
        | Effect::Reflexive { .. }
        | Effect::GetEmblem { .. }
        | Effect::WinGame(_)
        | Effect::TakeDesignation { .. }
        | Effect::VentureIntoUndercity { .. }
        | Effect::Venture { .. }
        | Effect::RingTempts(_)
        | Effect::LoseGame(_)
        | Effect::FirstWilling(..)
        | Effect::FirstToPay { .. }
        | Effect::ControlPlayer(..)
        | Effect::RestartGame { .. }
        | Effect::EndTurn
        | Effect::AdditionalStep(_)
        | Effect::AdditionalStepPhases(..)
        | Effect::AdditionalPhases { .. }
        | Effect::PhasesAfterSecondMain(_)
        | Effect::Shuffle { .. }
        | Effect::ChangeSpeed { .. }
        | Effect::ExtraTurn(..) => None,
    }
}

/// The objects named one at a time that the instructions before the one being read may have
/// moved: a target by its place, the ability's source, what that is attached to, what the
/// ability triggered on and what a delayed ability carries. A set named by what is in it ([`Objects::All`] and the like) is
/// read anew each time, and [`Objects::Those`] follows what moved. This also records whether
/// an earlier instruction may have filled the group that [`Objects::LookedAt`] reads.
#[derive(Clone, Copy)]
pub(super) struct Moved(u64);

impl Moved {
    pub(super) const NONE: Moved = Moved(0);
    const LOOKED: Moved = Moved(1 << 32);
    const THIS: u64 = 1 << 31;
    const ATTACHED_TO: u64 = 1 << 30;
    const TRIGGERED_ON: u64 = 1 << 29;
    const CARRIED: u64 = 1 << 28;

    /// The bit of `objects`, if it is such a name. A target past the bits is not followed.
    const fn bit(objects: &Objects) -> u64 {
        match objects {
            Objects::Target(target) if target.index() < 28 => 1 << target.index(),
            Objects::This | Objects::ThisIn(_) => Moved::THIS,
            Objects::AttachedTo => Moved::ATTACHED_TO,
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) | Objects::TriggeringSpellTarget => {
                Moved::TRIGGERED_ON
            }
            Objects::Carried | Objects::CarriedYouControl => Moved::CARRIED,
            Objects::And(one, other) => Moved::bit(one) | Moved::bit(other),
            Objects::AttachedToOf(inner) => Moved::bit(inner),
            Objects::Target(_)
            | Objects::CarriedPart(_)
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::LookedAt
            | Objects::Granter
            | Objects::TriggeredDealer
            | Objects::Creator
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_) => 0,
        }
    }

    /// These and `objects`. A source that left is attached to nothing ([`Objects::AttachedTo`]).
    pub(super) const fn with(self, objects: &Objects) -> Moved {
        let attached = match objects {
            Objects::And(one, other) => return self.with(one).with(other),
            Objects::This => Moved::ATTACHED_TO,
            Objects::Target(_)
            | Objects::AttachedTo
            | Objects::AttachedToOf(_)
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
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
            | Objects::Other(_) => 0,
        };
        Moved(self.0 | Moved::bit(objects) | attached)
    }

    /// What either of two ways through an effect may have moved.
    pub(super) const fn or(self, other: Moved) -> Moved {
        Moved(self.0 | other.0)
    }

    /// The references available after a single instruction and which of them it moved.
    pub(super) const fn after(self, effect: &Effect) -> Moved {
        // Revealing from the top of a library shows cards that "the rest" then reads, as does
        // revealing until a card that leaves them there.
        if matches!(
            effect,
            Effect::LookAt { .. }
                | Effect::Reveal(Objects::LibraryTop { .. })
                | Effect::RevealUntil { then: None, .. }
        ) {
            return self.or(Moved::LOOKED);
        }
        match moved_by(effect) {
            Some(objects) => self.with(objects),
            None => self,
        }
    }

    pub(super) const fn has(self, objects: &Objects) -> bool {
        self.0 & Moved::bit(objects) != 0
    }

    pub(super) const fn has_looked(self) -> bool {
        self.0 & Moved::LOOKED.0 != 0
    }
}

impl super::Scope<'_> {
    /// Whether no instruction before has moved `objects`: what it was is then asked where it is.
    pub(super) const fn unmoved(self, objects: &Objects) -> Checked {
        if self.moved.has(objects) {
            Err(Malformed::LastKnown)
        } else {
            Ok(())
        }
    }

    /// Whether its controller, its owner and its numbers can be read: of a target they are
    /// kept through a move (`vellum_rules`' `Known`), and of anything else only while no
    /// instruction before has moved it. [`super::departed`] has the power and toughness of what
    /// the ability triggered on.
    pub(super) const fn kept(self, objects: &Objects) -> Checked {
        match objects {
            Objects::Target(_) => Ok(()),
            Objects::This
            | Objects::AttachedTo
            | Objects::AttachedToOf(_)
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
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
            | Objects::Other(_) => self.unmoved(objects),
        }
    }
}

pub(super) use super::look_places::dig;

/// Whether `effect` is a search that asks what no search can do: one card of each of two or
/// more kinds (at most 32) names as many kinds as cards, a found card that arrives some way
/// attacks nothing, and only a search of a library finds these.
#[allow(clippy::wildcard_enum_match_arm, reason = "only searches ask this")]
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each search that can't be said"
)]
pub(super) const fn unsayable_search(effect: &Effect) -> bool {
    match effect {
        Effect::Search {
            filter,
            count,
            found: Found::RevealOneOfEachToHand,
            ..
        } => !matches!((filter, count), (Filter::AnyOf([_, _]), Amount::Fixed(2))),
        Effect::Search {
            filter,
            count,
            found: Found::OneOfEach(to),
            ..
        } => {
            if let (Filter::AnyOf(kinds), Amount::Fixed(n)) = (filter, count) {
                !(kinds.len() >= 2
                    && kinds.len() <= u32::BITS as usize
                    && (*n as usize) == kinds.len()
                    && matches!(to, PutTo::Graveyard | PutTo::Hand { .. }))
            } else {
                true
            }
        }
        // "Exactly two cards".
        Effect::Search {
            count,
            found: Found::DifferentNamesOpponentSplitToHand,
            ..
        } => !matches!(count, Amount::Fixed(2)),
        // "A card named [first] and/or a card named [second]", put onto the battlefield, and
        // "a card named [first], [second], and [third]", put into the searcher's hand.
        Effect::SearchZones {
            zones: [Zone::Library, Zone::Graveyard],
            filter: Filter::AnyOf([_, _, _]),
            count: Amount::Fixed(3),
            found: Found::OneOfEach(PutTo::Hand { reveal: true }),
            either: false,
            ..
        }
        | Effect::SearchZones {
            zones: [Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: Filter::AnyOf([_, _]),
            count: Amount::Fixed(2),
            found: Found::OneOfEach(PutTo::Battlefield { .. }),
            either: true,
            ..
        } => false,
        // One card to the first place is `Found::Split`, and a search that can find no more than go
        // there never splits.
        Effect::Search {
            found: Found::SplitMany { count: first, .. },
            count,
            ..
        }
        | Effect::SearchZones {
            found: Found::SplitMany { count: first, .. },
            count,
            ..
        } => *first < 2 || matches!(count, Amount::Fixed(n) if *n <= *first),
        Effect::SearchZones {
            found:
                Found::DifferentQualityOpponentShuffles { .. }
                | Found::RevealOneOfEachToHand
                | Found::RandomDistinctToHand { .. }
                | Found::OneOfEach(_)
                | Found::OntoBattlefieldUpToTotal { .. }
                | Found::Sorted { .. }
                | Found::ByType(_)
                | Found::MayEnterElseHand(_)
                | Found::MayEnterTappedIfElseHand(_)
                | Found::MayEnterInsteadOfHandIf(_)
                | Found::TappedWithCounters { .. }
                | Found::OntoBattlefieldWithCounters { .. }
                | Found::DifferentNamesOpponentSplit { .. }
                | Found::DifferentNamesOpponentSplitRestToHand { .. } | Found::DifferentNamesTargetSplitRestToHand { .. }
                | Found::DifferentNamesOpponentSplitToHand
                | Found::DifferentNamesOntoBattlefieldTapped
                | Found::DifferentNamesOntoBattlefield
                | Found::DifferentNamesRevealToHand
                | Found::DifferentNamesExileWithThis
                | Found::OntoBattlefieldTappedWithoutShuffle
                // Only a library search attaches what it finds to a player.
                | Found::OntoBattlefieldAttachedToPlayer(_),
            ..
        }
        // One question, about one card.
        | Effect::Search {
            found:
                Found::MayEnterElseHand(_)
                | Found::MayEnterTappedIfElseHand(_)
                | Found::MayEnterInsteadOfHandIf(_),
            count: Amount::Fixed(0 | 2..),
            ..
        }
        // The count of cards exiled from one zone is a search of several.
        | Effect::Search {
            found: Found::ExileCounting { .. },
            ..
        }
        // Cards are told apart by power alone so far.
        | Effect::Search {
            found:
                Found::DifferentQualityOpponentShuffles {
                    quality:
                        Quality::CardType
                        | Quality::PermanentType
                        | Quality::BasicLandType
                        | Quality::CreatureType
                        | Quality::Color
                        | Quality::Name
                        | Quality::CounterKind
                        | Quality::Controller
                        | Quality::ManaValue
                        | Quality::ColorPair
                        | Quality::ManaCost,
                    ..
                },
            ..
        }
        // The count is the instruction's own.
        | Effect::RevealUntilCounted {
            then: Revealed {
                matches: 0 | 2..,
                ..
            },
            ..
        }
        // A reveal until no card is accepted would reveal the whole library for nothing.
        | Effect::RevealUntil {
            then: Some(Revealed { matches: 0, .. }),
            ..
        } => true,
        _ => false,
    }
}

/// Whether `effect` names a destination that only a look has outside one:
/// [`PutTo::BattlefieldOrHand`], which asks about the battlefield, or
/// [`PutTo::BattlefieldFaceDown`].
pub(super) const fn misplaced_destination(effect: &Effect) -> bool {
    const fn only_a_look(to: PutTo) -> bool {
        matches!(
            to,
            PutTo::BattlefieldOrHand { .. }
                | PutTo::BattlefieldOrHandIf { .. }
                | PutTo::MayEnterMatchingElseHand(_)
                | PutTo::BattlefieldFaceDown(_)
                | PutTo::BattlefieldLandsTapped
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::CastFreeOrBottom
                | PutTo::LibraryBottom
                | PutTo::RevealOnTop
        )
    }
    if let Effect::Search {
        found:
            Found::Split { first, rest }
            | Found::SplitMany { first, rest, .. }
            | Found::Sorted {
                then: first,
                otherwise: rest,
                ..
            }
            | Found::ByType(ByType {
                matching: first,
                otherwise: rest,
                ..
            }),
        ..
    }
    | Effect::SearchZones {
        found: Found::Split { first, rest } | Found::SplitMany { first, rest, .. },
        ..
    } = effect
    {
        only_a_look(*first) || only_a_look(*rest)
    } else if let Effect::RevealUntil {
        then: Some(Revealed { found, .. }),
        ..
    }
    | Effect::RevealUntilCounted {
        then: Revealed { found, .. },
        ..
    } = effect
    {
        // The card found may enter under the control of the one who had it revealed, or be cast.
        !matches!(
            found,
            PutTo::BattlefieldUnderYours { .. } | PutTo::CastFreeOrBottom
        ) && only_a_look(*found)
    } else {
        false
    }
}

/// Whether `effect` keeps mana until some time other than the end of combat or of the turn, which
/// are the only times kept mana empties, or keeps restricted mana until any time but the end of
/// the turn, the one an entry of restricted mana has a flag for. [`Effect::AddManaOfOneColor`]
/// keeps no restricted mana.
pub(super) const fn keeps_mana_too_long(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::AddManaKept { until, .. }
        | Effect::AddManaKeptInColors(crate::KeptManaInColors { until, .. })
            if !matches!(until, Duration::EndOfCombat | Duration::EndOfTurn)
    ) || matches!(
        effect,
        Effect::AddManaKeptRestricted { until, .. } if !matches!(until, Duration::EndOfTurn)
    ) || matches!(
        effect,
        Effect::AddManaOfOneColor { terms, .. }
            if match terms.kept {
                Some(Duration::EndOfCombat | Duration::EndOfTurn) => terms.spent_only.is_some(),
                Some(_) => true,
                None => false,
            }
    )
}

/// Whether `effect` lasts until its source exiles another card but is no permission to play one.
pub(super) const fn outlasts_no_exile(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Modify {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::ModifyByChoice(crate::effect::ByChoice {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        }) | Effect::ChangeText {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::ChangeRule {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::ChangeMana {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        } | Effect::BecomeCopy {
            duration: Duration::UntilAnotherExiledWithThis,
            ..
        }
    )
}

/// Whether each of `changed` is a change a permanent can enter with ([`PutOnto::changed`]).
/// [`crate::Modification::Grant`] names one of the grants of the face the instruction is on.
pub(super) const fn enters_changed(changed: &[crate::Modification]) -> bool {
    let mut i = 0;
    while i < changed.len() {
        if !matches!(
            changed[i],
            crate::Modification::AddSubtypeWord(_)
                | crate::Modification::AddKeywords(_)
                | crate::Modification::AddTypes(_)
                | crate::Modification::AddColorWords(_)
                | crate::Modification::LoseAllAbilities
                | crate::Modification::SetTypes(_)
                | crate::Modification::SetSubtypeWord(_)
                | crate::Modification::Grant(_)
                | crate::Modification::SetBasePt(&Amount::Fixed(_), &Amount::Fixed(_))
        ) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether each ability `changed` grants is one of the `grants` its face lists ([`crate::Face`]).
pub(super) const fn grants_listed(changed: &[crate::Modification], grants: usize) -> bool {
    let mut i = 0;
    while i < changed.len() {
        if let crate::Modification::Grant(grant) = changed[i]
            && grant.index() >= grants
        {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether the spec at `i` restricts its targets by who has them in a way no spec of its kind can:
/// "from a single graveyard" is said of graveyard cards, any number of them or a fixed one, "that
/// opponent controls" of permanents, and "from their graveyard"
/// ([`crate::TargetSpec::owned_by_target`]) of graveyard cards after one required target player.
pub(super) const fn misrestricted(targets: &[TargetSpec], i: usize) -> bool {
    let spec = &targets[i];
    let cards = matches!(spec.kind, TargetKind::GraveyardCard);
    let owner = match spec.owned_by_target {
        Some(owner) => owner as usize,
        None => i,
    };
    (spec.same_owner && !(cards && (spec.required() == 0 || spec.required() == spec.count)))
        // "Target creature card from that player's graveyard" is per owner.
        || !(matches!(spec.per, PerPlayer::No)
            || matches!(spec.kind, TargetKind::Permanent)
            || cards && matches!(spec.per, PerPlayer::Opponent))
        || (spec.owned_by_target.is_some()
            && !(cards
                && owner < i
                && matches!(targets[owner].kind, TargetKind::Player)
                && targets[owner].count == 1
                && !targets[owner].optional))
}
