//! Tracks references that an earlier instruction in the resolution could have moved.

use super::look_places::{misplaced_take, misplaced_total};
use crate::PerPlayer;
use crate::continuous::Duration;
use crate::effect::{
    Amount, Choose, Effect, Found, LibraryOrder, LibraryRest, Objects, PutTo, Quality, Revealed,
    Taken,
};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{ByType, PutOnto, TargetKind, TargetSpec, TransformedAttached};

use super::{Checked, Malformed};

/// The objects an instruction sets out to move from where they are, if it names them: a new object
/// once it has ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)): "An object that
/// moves from one zone to another becomes a new object with no memory of, or relation to, its
/// previous existence."
#[allow(clippy::too_many_lines)] // One exhaustive match, a line per instruction that moves nothing.
pub(super) const fn moved_by(effect: &Effect) -> Option<&Objects> {
    match effect {
        Effect::Counter(objects)
        | Effect::CounterInto {
            spells: objects, ..
        }
        | Effect::Destroy { objects, .. }
        | Effect::Exile(objects)
        | Effect::Airbend(objects)
        | Effect::DiscardCards(objects)
        | Effect::ExileUntilThisLeaves(objects)
        | Effect::Bring(crate::Bring::ExileUntilLeaves { objects, .. })
        | Effect::ExileLinked(objects)
        | Effect::Sacrifice(objects)
        | Effect::ReturnToHand(objects)
        | Effect::PutIntoGraveyard(objects)
        | Effect::ReturnToBattlefield(objects)
        | Effect::PutOntoBattlefield(PutOnto { objects, .. })
        | Effect::PutOntoAttached {
            put: PutOnto { objects, .. },
            ..
        }
        | Effect::ReturnTransformed { cards: objects, .. }
        | Effect::ReturnTransformedAttached(TransformedAttached { cards: objects, .. })
        | Effect::PutIntoLibrary { objects, .. }
        | Effect::Manifest(crate::Manifest { cards: objects, .. })
        | Effect::ShuffleInto { cards: objects, .. } => Some(objects),
        // Meld exiles this object, and the permanent it melds into is another object.
        // Cumulative upkeep, unpaid, sacrifices this permanent.
        Effect::Meld(_) | Effect::MeldAttacking(_) | Effect::CumulativeUpkeep => {
            Some(&Objects::This)
        }
        // Ward, unpaid, counters the spell or ability that targeted.
        Effect::OnStack(crate::StackEffect::Ward) => Some(&Objects::TriggeredOn),
        // Changing a target, taking a spell, doubling its X and giving it rebound move nothing, and a spell to be
        // plotted moves only as it resolves.
        Effect::OnStack(
            crate::StackEffect::ChangeTargets { .. }
            | crate::StackEffect::GainControl { .. }
            | crate::StackEffect::GainsRebound(_)
            | crate::StackEffect::PlotAsResolves(_)
            | crate::StackEffect::DoubleX(_)
            | crate::StackEffect::CopyTargeting { .. },
        )
        | Effect::Sequence(_)
        | Effect::RollDie(crate::Roll { .. })
        | Effect::RollAgain
        | Effect::If { .. }
        | Effect::May { .. }
        | Effect::Unless { .. }
        | Effect::EachMayPay { .. }
        | Effect::ForEachPlayer { .. }
        | Effect::ForEachObject { .. }
        | Effect::ForEachColor(_)
        | Effect::OneOf(_)
        | Effect::Repeat { .. }
        | Effect::Choose { .. }
        | Effect::ChooseCards { .. }
        | Effect::KeepByPowerSacrificeRest { .. }
        | Effect::KeepByTypeSacrificeRest { .. }
        | Effect::SacrificeChosen { .. }
        | Effect::ChooseAtRandom(_)
        | Effect::ChooseFor(_)
        | Effect::Transform(_)
        | Effect::Flip(_)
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
        | Effect::Bring(_)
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
        | Effect::DealDamage { .. }
        | Effect::DealDamageExcess { .. }
        | Effect::DealDamageUnpreventable { .. }
        | Effect::PreventDamage { .. }
        | Effect::GainLife { .. }
        | Effect::LoseLife { .. }
        | Effect::LoseLifeUnlessEach { .. }
        | Effect::SetLife { .. }
        | Effect::CreateTokens { .. }
        | Effect::CreateSizedTokens(_)
        | Effect::CreateTokensWithCounters(_)
        | Effect::CreateCopies { .. }
        | Effect::BecomeCopy { .. }
        | Effect::Mutate(_)
        | Effect::AddCounters { .. }
        | Effect::AddCounterOfChoice { .. }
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
        | Effect::AddManaInAnyCombinationOf(_)
        | Effect::AddManaOfOneColor { .. }
        | Effect::AddProduct { .. }
        | Effect::Modify { .. }
        | Effect::ModifyByChoice(_)
        | Effect::ChangeText { .. }
        | Effect::NoteLifeTotal(_)
        | Effect::ExchangeLife { .. }
        | Effect::ExchangeControl(..)
        | Effect::DealDamageSplit { .. }
        | Effect::DealDamageFrom { .. }
        | Effect::Fight(..)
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
        | Effect::ControlPlayer(..)
        | Effect::RestartGame { .. }
        | Effect::EndTurn
        | Effect::AdditionalStep(_)
        | Effect::AdditionalStepPhases(..)
        | Effect::AdditionalPhases { .. }
        | Effect::Shuffle { .. }
        | Effect::ChangeSpeed { .. }
        | Effect::ExtraTurn(..) => None,
    }
}

/// What an instruction did to the objects that [`Objects::Those`] names after it.
#[derive(Clone, Copy)]
pub(super) enum Those {
    Sacrificed,
    /// What a player chose, which has not moved.
    Chosen,
    /// Anything else, or nothing yet.
    Other,
}

impl Those {
    /// After `effect`. What a branch of a condition in it did is not followed.
    pub(super) const fn after(effect: &Effect) -> Those {
        if let Effect::May { effect, .. } = effect {
            Those::after(effect)
        } else if let Effect::Sequence([.., last]) = effect {
            Those::after(last)
        } else if matches!(
            effect,
            Effect::Sacrifice(_) | Effect::SacrificeChosen { .. }
        ) {
            Those::Sacrificed
        } else if matches!(effect, Effect::Choose { .. }) {
            Those::Chosen
        } else {
            Those::Other
        }
    }
}

/// The objects named one at a time that the instructions before the one being read may have
/// moved: a target by its place, the ability's source, what that is attached to, what the
/// ability triggered on and what a delayed ability carries. A set named by what is in it ([`Objects::All`] and the like) is
/// read anew each time, and [`Objects::Those`] follows what moved.
#[derive(Clone, Copy)]
pub(super) struct Moved(u32);

impl Moved {
    pub(super) const NONE: Moved = Moved(0);
    const THIS: u32 = 1 << 31;
    const ATTACHED_TO: u32 = 1 << 30;
    const TRIGGERED_ON: u32 = 1 << 29;
    const CARRIED: u32 = 1 << 28;

    /// The bit of `objects`, if it is such a name. A target past the bits is not followed.
    const fn bit(objects: &Objects) -> u32 {
        match objects {
            Objects::Target(target) if target.index() < 28 => 1 << target.index(),
            Objects::This | Objects::ThisIn(_) => Moved::THIS,
            Objects::AttachedTo => Moved::ATTACHED_TO,
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) | Objects::TriggeringSpellTarget => {
                Moved::TRIGGERED_ON
            }
            Objects::Carried | Objects::CarriedYouControl => Moved::CARRIED,
            Objects::And(one, other) => Moved::bit(one) | Moved::bit(other),
            Objects::Target(_)
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::Granter
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::ExiledWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_) => 0,
        }
    }

    /// These and `objects`. A source that has left is attached to nothing
    /// ([`Objects::AttachedTo`]).
    pub(super) const fn with(self, objects: &Objects) -> Moved {
        let attached = match objects {
            Objects::And(one, other) => return self.with(one).with(other),
            Objects::This => Moved::ATTACHED_TO,
            Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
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

    pub(super) const fn has(self, objects: &Objects) -> bool {
        self.0 & Moved::bit(objects) != 0
    }
}

impl super::Scope<'_> {
    /// Whether no instruction before has moved `objects`: what it was is then asked of it
    /// where it is.
    pub(super) const fn unmoved(self, objects: &Objects) -> Checked {
        if self.moved.has(objects) {
            Err(Malformed::LastKnown)
        } else {
            Ok(())
        }
    }

    /// Whether its controller, its owner and its numbers can be read: of a target they are
    /// kept through a move (`vellum_rules`' `Known`), and of anything else only while no
    /// instruction before has moved it.
    pub(super) const fn kept(self, objects: &Objects) -> Checked {
        match objects {
            Objects::Target(_) => Ok(()),
            Objects::This
            | Objects::AttachedTo
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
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

/// A look at the top of a library ([`Effect::Dig`]). Only the exile of cards face down is
/// built for a library apart from the looker's: every other way takes cards into the looker's
/// own hand or puts them in an order. So the rest go to the bottom at random, except in the
/// controller's own library, where they may go in any order.
#[allow(clippy::too_many_lines)] // One exhaustive match of what each way of taking cards allows.
pub(super) const fn dig(effect: &Effect) -> Checked {
    let Effect::Dig {
        library,
        take,
        top,
        rest,
        ..
    } = effect
    else {
        return Ok(());
    };
    if misplaced_take(take) || misplaced_total(take, *top) {
        return Err(Malformed::Dig);
    }
    match (take, rest) {
        (Taken::FaceDown(1..), LibraryRest::Bottom(LibraryOrder::Random)) if *top == 0 => Ok(()),
        // Another player may know the order of their own library, which the looker would change.
        (Taken::FaceDown(1..), LibraryRest::Bottom(LibraryOrder::Any))
            if *top == 0 && matches!(library, None | Some(crate::Players::You)) =>
        {
            Ok(())
        }
        (Taken::FaceDown(_), _) => Err(Malformed::Dig),
        // "Then shuffle" is worded only after a choice of cards to put somewhere.
        (take, LibraryRest::Shuffled) if !matches!(take, Taken::Choose(_)) || *top > 0 => {
            Err(Malformed::Dig)
        }
        _ if library.is_some() => Err(Malformed::Dig),
        // The two piles are all the cards, and only the graveyard is built for the other one.
        (
            Taken::FaceDownPile { .. }
            | Taken::RevealedPiles { .. }
            | Taken::SeparatedBy { .. }
            | Taken::ExiledPiles { .. },
            rest,
        ) if *top > 0 || !matches!(rest, LibraryRest::Graveyard) => Err(Malformed::Dig),
        (
            Taken::ChooseThen(
                Choose {
                    filter: Filter::Any,
                    ..
                },
                _,
            ),
            _,
        ) if *top == 0 => Ok(()),
        // "A creature card and/or a land card": two picks that may each take nothing.
        (Taken::ChooseThen(first, then) | Taken::ChooseThenRevealed(first, then), _)
            if *top == 0 && first.up_to && then.up_to =>
        {
            Ok(())
        }
        // "If you don't" follows a choice that may take nothing, and both look at all the cards.
        (Taken::ChooseElse(first, otherwise), _) if *top > 0 || !first.up_to || otherwise.up_to => {
            Err(Malformed::Dig)
        }
        (Taken::ChooseThen(..) | Taken::ChooseThenRevealed(..), _) => Err(Malformed::NotYet(
            "a look with two picks whose first names a kind of card, or that puts cards on top",
        )),
        // The cards are taken from among those looked at, none kept back for the top.
        (
            Taken::ExiledOneOfEachType
            | Taken::OneOfEachCastNoncreatureType
            | Taken::ChooseRevealed(_)
            | Taken::ChooseLooked(_),
            _,
        ) if *top > 0 => Err(Malformed::Dig),
        // One card for each of two or more kinds, all to one place where nothing more is asked.
        (Taken::OneOfEach(filter, to), _) => {
            let kinds = matches!(filter, Filter::AnyOf([_, _, ..]));
            let place = matches!(
                to,
                PutTo::Battlefield { .. }
                    | PutTo::Hand { reveal: false }
                    | PutTo::BattlefieldOrHand {
                        only: crate::Types::NONE,
                        your_turn: false,
                        ..
                    }
            );
            if *top == 0 && kinds && place {
                Ok(())
            } else {
                Err(Malformed::Dig)
            }
        }
        // A card revealed is not revealed again, and none is offered the battlefield alone.
        (
            Taken::IntoHand(Amount::Divided { .. })
            | Taken::ChooseRevealed(Choose {
                to:
                    PutTo::BattlefieldOrHand { .. }
                    | PutTo::BattlefieldOrHandIf { .. }
                    | PutTo::Hand { reveal: true },
                ..
            }),
            _,
        ) => Err(Malformed::Dig),
        // Only a choice that may stop short has "with different powers", and only a quality
        // with one value for each card can differ.
        (Taken::Choose(choose) | Taken::ChooseRevealed(choose), _)
            if choose.different.is_some()
                && !(choose.up_to
                    && choose.count > 1
                    && matches!(choose.different, Some(Quality::Power | Quality::Name))) =>
        {
            Err(Malformed::Dig)
        }
        // "You may put it onto the battlefield" offers one card.
        (
            Taken::Choose(Choose {
                count,
                to: PutTo::BattlefieldOrHand { .. } | PutTo::BattlefieldOrHandIf { .. },
                ..
            }),
            _,
        ) if *count != 1 => Err(Malformed::Dig),
        _ => Ok(()),
    }
}

/// Whether `effect` is a search that asks what no search can do: one card of each of two or
/// three kinds names as many kinds as cards, a found card that arrives some way attacks
/// nothing, and only a search of a library finds these.
#[allow(clippy::wildcard_enum_match_arm, reason = "only searches ask this")]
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
            !(matches!(
                (filter, count),
                (Filter::AnyOf([_, _]), Amount::Fixed(2))
                    | (Filter::AnyOf([_, _, _]), Amount::Fixed(3))
            ) && matches!(to, PutTo::Graveyard | PutTo::Hand { .. }))
        }
        // "A card named [first] and/or a card named [second]", from the zones the searcher
        // chooses, both put onto the battlefield.
        Effect::SearchZones {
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
                | Found::OneOfEach(_)
                | Found::Sorted { .. }
                | Found::ByType(_)
                | Found::MayEnterElseHand(_)
                | Found::TappedWithCounters { .. }
                | Found::DifferentNamesOpponentSplit { .. }
                | Found::DifferentNamesOntoBattlefieldTapped
                | Found::DifferentNamesRevealToHand
                | Found::DifferentNamesExileWithThis
                | Found::OntoBattlefieldTappedWithoutShuffle,
            ..
        }
        // One question, about one card.
        | Effect::Search {
            found: Found::MayEnterElseHand(_),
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
                        | Quality::ColorPair,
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
                | PutTo::BattlefieldFaceDown(_)
                | PutTo::BattlefieldLandsTapped
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::CastFreeOrBottom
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

/// Whether `effect` lasts until its source exiles another card but is no permission to play one:
/// only a permission to play a card exiled with the source knows which card is "another".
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

/// Whether each ability that `changed` grants is among the `grants` abilities its face lists
/// ([`crate::Face::grants`]).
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

/// Whether the spec at `i` restricts its targets by who has them in a way no spec of its kind
/// can: "from a single graveyard" is said of graveyard cards, any number of them or a fixed one,
/// "that opponent controls" of permanents, and "from their graveyard"
/// ([`crate::TargetSpec::owned_by_target`]) of graveyard cards after one required target
/// player.
pub(super) const fn misrestricted(targets: &[TargetSpec], i: usize) -> bool {
    let spec = &targets[i];
    let cards = matches!(spec.kind, TargetKind::GraveyardCard);
    let owner = match spec.owned_by_target {
        Some(owner) => owner as usize,
        None => i,
    };
    (spec.same_owner && !(cards && (spec.required() == 0 || spec.required() == spec.count)))
        || (!matches!(spec.per, PerPlayer::No) && !matches!(spec.kind, TargetKind::Permanent))
        || (spec.owned_by_target.is_some()
            && !(cards
                && owner < i
                && matches!(targets[owner].kind, TargetKind::Player)
                && targets[owner].count == 1
                && !targets[owner].optional))
}

/// Whether [`Effect::PutOntoAttached`] can carry out `put`, which names one card or the cards an
/// instruction before chose: the player chooses a host for each before any moves. An attachment
/// is never attacking.
pub(super) const fn attaches_each(put: &PutOnto, ability: &crate::Ability) -> bool {
    let named = if let Objects::Target(spec) = put.objects {
        let targets = ability.targets();
        spec.index() >= targets.len() || !targets[spec.index()].several()
    } else {
        matches!(
            put.objects,
            Objects::This
                | Objects::ThisIn(_)
                | Objects::TriggeredOn
                | Objects::TriggeredOnIn(_)
                | Objects::TriggeringSpellTarget
                | Objects::Each
                | Objects::Those
                | Objects::LastOfThose
        )
    };
    named && put.attacking.is_none() && put.attacking_if.is_none()
}
