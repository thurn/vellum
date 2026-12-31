//! Tracks references that an earlier instruction in the resolution could have moved.

use crate::ManaGain;
use crate::PerPlayer;
use crate::continuous::Duration;
use crate::effect::{Amount, Effect, Found, Objects, Players, PutTo, Revealed};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{ByType, PutOnto, TargetKind, TargetSpec, TransformedAttached};

use super::{Checked, Malformed};

mod searches;

pub(super) use searches::unsayable_search;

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
pub(super) const fn moved_by(effect: &Effect) -> Option<&Objects> {
    match effect {
        Effect::OwnersPut(effect) => moved_by(effect),
        Effect::Counter(objects)
        | Effect::OnStack(
            crate::StackEffect::CounterThenMayCopy { spell: objects, .. }
            | crate::StackEffect::CounterToLibraryEnd(objects)
            | crate::StackEffect::CounterToLibraryBottom(objects)
            | crate::StackEffect::CounterOntoBattlefield(objects, _)
            | crate::StackEffect::ExileRemembered { spell: objects, .. }
            | crate::StackEffect::PutRemembered { card: objects, .. },
        )
        | Effect::CounterInto {
            spells: objects, ..
        }
        | Effect::Destroy { objects, .. }
        | Effect::Keyword(
            crate::KeywordEffect::DestroyThenDamageByPower { objects, .. }
            | crate::KeywordEffect::ReturnConverted(objects),
        )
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
            | crate::ChoiceEffect::ReturnOneOf { among: objects, .. }
            | crate::ChoiceEffect::ReturnWithinPower { among: objects, .. },
        )
        | Effect::PutOntoBattlefield(PutOnto { objects, .. })
        | Effect::PutOntoAttached {
            put: PutOnto { objects, .. },
            ..
        }
        | Effect::ReturnTransformed { cards: objects, .. }
        | Effect::ReturnFlipped(objects)
        | Effect::ReturnWithLandsTapped(objects)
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
            | crate::StackEffect::ExileOnResolveWith(..)
            | crate::StackEffect::SuspendAsResolves(..)
            | crate::StackEffect::MayExileLinkedAsResolves(_)
            | crate::StackEffect::CounterOpposingEntries
            | crate::StackEffect::CounterAbilities(_)
            | crate::StackEffect::RetargetAnyOthers
            | crate::StackEffect::RetargetByGreatestReveal { .. }
            | crate::StackEffect::DoubleX(_)
            | crate::StackEffect::SetX { .. }
            | crate::StackEffect::CounterOpponentsUnlessPaid(_)
            | crate::StackEffect::CopyTargeting { .. }
            | crate::StackEffect::CopyForEachLegal { .. }
            | crate::StackEffect::CopyForEachPermanentOrPlayer(_)
            | crate::StackEffect::CopyForPaidTargets(_)
            | crate::StackEffect::CopyForOtherOpponents
            | crate::StackEffect::CopyControlledExceptSelf
            | crate::StackEffect::ExileOtherSpellsAndCounterAbilities,
        )
        | Effect::Sequence(_)
        | Effect::RollDie(crate::Roll { .. })
        | Effect::RollAgain
        | Effect::ReverseTurnOrder
        | Effect::If { .. }
        | Effect::May { .. }
        | Effect::Unless { .. }
        | Effect::UnlessAny { .. }
        | Effect::EachMayPay { .. }
        | Effect::ForEachPlayer { .. }
        | Effect::ForLinkedPlayer(_)
        | Effect::ForEachObject { .. }
        | Effect::ForEachTarget { .. }
        | Effect::ForEachColor(_)
        | Effect::WithSavedCount(..)
        | Effect::OneOf(_)
        | Effect::Repeat { .. }
        | Effect::Choose { .. }
        | Effect::ChooseCards { .. }
        | Effect::Keep(_)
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
        | Effect::RegenerateThen { .. }
        | Effect::RemoveAllDamage(_)
        | Effect::Tap(_)
        | Effect::Untap(_)
        | Effect::SwapTapped(_)
        | Effect::SkipNextUntap(_)
        | Effect::Unattach(_)
        | Effect::ReattachAura { .. }
        | Effect::ReattachEachToChosenOpponent(_)
        | Effect::ExiledInstead { .. }
        | Effect::PhaseOut(_)
        | Effect::PhaseOutUntilThisLeaves { .. }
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
        | Effect::DrawUpTo { .. }
        | Effect::DiscardAtRandom { .. }
        | Effect::DiscardAnyNumberAtRandom { .. }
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
        | Effect::DealDamageUnstoppable { .. }
        | Effect::PreventDamage { .. }
        | Effect::GainLife { .. }
        | Effect::LoseLife { .. }
        | Effect::LoseLifeUnlessEach { .. }
        | Effect::SetLife { .. }
        | Effect::CreateTokens { .. }
        | Effect::CreateTokensTogether(..)
        | Effect::CreateTokensOfEach { .. }
        | Effect::CreateSizedTokens(_)
        | Effect::CreateTokensWithCounters(_)
        | Effect::CreateTokensBlocking(_)
        | Effect::CreateTokensAttachedToPlayer { .. }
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
        | Effect::DoublePlayerCounters { .. }
        | Effect::MoveCounter { .. }
        | Effect::MoveOneOfEachMissingCounter { .. }
        | Effect::MoveSomeCounters { .. }
        | Effect::PutCountersOf { .. }
        | Effect::AddCountersToBoth { .. }
        | Effect::AddCounterKinds { .. }
        | Effect::PutOneOfEachTriggeredCounterKind(_)
        | Effect::PutTriggeredCounters(_)
        | Effect::AddCountersUpTo { .. }
        | Effect::EntersWithAdditional { .. }
        | Effect::Monstrosity(_)
        | Effect::Adapt(_)
        | Effect::MarkAbilityUsed
        | Effect::ItBecomes(_)
        | Effect::Proliferate
        | Effect::Mana(_)
        | Effect::Modify { .. }
        | Effect::ModifyByChoice(_)
        | Effect::ChangeText { .. }
        | Effect::NoteLifeTotal(_)
        | Effect::LinkPlayer(_)
        | Effect::LinkChosen
        | Effect::NoteLifeLost
        | Effect::GainLinkedLife
        | Effect::ExchangeLife { .. }
        | Effect::ExchangeLifeAndPower { .. }
        | Effect::ExchangeLifeAndToughness { .. }
        | Effect::ExchangeLifeBetween(_)
        | Effect::ExchangeControl(..)
        | Effect::SacrificeAndReturn { .. }
        | Effect::ExchangeRulesText(..)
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
        | Effect::AttachToPlayer { .. }
        | Effect::PutOntoAttachedToPlayer { .. }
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
        | Effect::DrawGame
        | Effect::TakeDesignation { .. }
        | Effect::VentureIntoUndercity { .. }
        | Effect::Venture { .. }
        | Effect::RingTempts(_)
        | Effect::LoseGame(_)
        | Effect::FirstWilling(..)
        | Effect::FirstToPay { .. }
        | Effect::ControlPlayer(..)
        | Effect::ControlPlayerBy { .. }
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
/// an earlier instruction may have filled the group that [`Objects::LookedAt`] reads and whether
/// one rolled a die.
#[derive(Clone, Copy)]
pub(super) struct Moved(u64);

impl Moved {
    pub(super) const NONE: Moved = Moved(0);
    const LOOKED: Moved = Moved(1 << 32);
    const ROLLED: Moved = Moved(1 << 33);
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
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Granter
            | Objects::TriggeredDealer
            | Objects::Creator
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::PutIntoGraveyardThisWay
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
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
            | Objects::NotedByThisStill(_)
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
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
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
        // One die leaves its result for `Amount::DieResult`.
        if matches!(effect, Effect::RollDie(crate::Roll { dice: None, .. })) {
            return self.or(Moved::ROLLED);
        }
        match moved_by(effect) {
            Some(objects) => self.with(objects),
            None => self,
        }
    }

    pub(super) const fn has(self, objects: &Objects) -> bool {
        self.0 & Moved::bit(objects) != 0
    }

    pub(super) const fn has_rolled(self) -> bool {
        self.0 & Moved::ROLLED.0 != 0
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
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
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
            | Objects::Other(_) => self.unmoved(objects),
        }
    }
}

pub(super) use super::look_places::dig;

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
                | PutTo::BattlefieldIfElseHand(_)
                | PutTo::BattlefieldFaceDown(_)
                | PutTo::BattlefieldMayTransform
                | PutTo::BattlefieldLandsTapped
                | PutTo::LandsTappedElseHand
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::BattlefieldAttachedTo(_)
                | PutTo::BattlefieldAttacking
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
        then:
            Some(Revealed {
                found: PutTo::BattlefieldIfElseHand(_),
                ..
            }),
        ..
    } = effect
    {
        // The only instruction whose walk reads the filter that sorts the card found.
        false
    } else if let Effect::RevealUntil {
        then: Some(Revealed { found, .. }),
        ..
    }
    | Effect::RevealUntilCounted {
        then: Revealed { found, .. },
        ..
    } = effect
    {
        // The card found may enter under the control of the one who had it revealed, enter
        // attacking, be offered for the battlefield or hand, or be cast.
        let allowed = matches!(
            found,
            PutTo::BattlefieldUnderYours { .. }
                | PutTo::BattlefieldAttachedTo(_)
                | PutTo::BattlefieldAttacking
                | PutTo::CastFreeOrBottom
        ) || matches!(
            found,
            PutTo::BattlefieldOrHand {
                only,
                your_turn: false,
                ..
            } if only.is_empty()
        );
        !allowed && only_a_look(*found)
    } else {
        false
    }
}

/// Whether `effect` keeps mana until some time other than the end of combat or of the turn, which
/// are the only times kept mana empties, or keeps restricted mana until any time but the end of
/// the turn, the one an entry of restricted mana has a flag for. [`crate::ManaGain::OfOneColor`]
/// keeps no restricted mana.
pub(super) const fn keeps_mana_too_long(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Mana(ManaGain::Kept { until, .. } | ManaGain::KeptInColors(crate::KeptManaInColors { until, .. }))
            if !matches!(until, Duration::EndOfCombat | Duration::EndOfTurn)
    ) || matches!(
        effect,
        Effect::Mana(ManaGain::KeptRestricted { until, .. }) if !matches!(until, Duration::EndOfTurn)
    ) || matches!(
        effect,
        Effect::Mana(ManaGain::OfOneColor { terms, .. })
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
        // An object has a name to set, never none.
        let named = matches!(changed[i], crate::Modification::SetName(name) if !name.is_empty());
        if !named
            && !matches!(
                changed[i],
                crate::Modification::AddSubtypeWord(_)
                    | crate::Modification::AddKeywords(_)
                    | crate::Modification::AddTypes(_)
                    | crate::Modification::AddColorWords(_)
                    | crate::Modification::SetColorWords(_)
                    | crate::Modification::LoseAllAbilities
                    | crate::Modification::SetTypes(_)
                    | crate::Modification::SetSubtypeWord(_)
                    | crate::Modification::Grant(_)
                    | crate::Modification::SetBasePt(&Amount::Fixed(_), &Amount::Fixed(_))
            )
        {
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
            || cards)
        // "In that player's graveyard" follows one required target permanent.
        || match spec.owned_by_controller_of_target {
            Some(of) => {
                !(cards
                    && (of as usize) < i
                    && matches!(targets[of as usize].kind, TargetKind::Permanent)
                    && targets[of as usize].count == 1
                    && !targets[of as usize].optional)
            }
            None => false,
        }
        || (spec.owned_by_target.is_some()
            && !(cards
                && owner < i
                && matches!(targets[owner].kind, TargetKind::Player)
                && targets[owner].count == 1
                && !targets[owner].optional))
}
