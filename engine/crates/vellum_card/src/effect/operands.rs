//! The expressions each instruction holds, whichever entry it is: every check reads these.
use super::taken_filters::{first_taken_of, taken_of};
use crate::effect::{
    Amount, Arrival, Attacking, ChoiceEffect, Condition, Effect, Objects, Players, Recipients,
};
use crate::{KeepEffect, ManaGain, PutOnto, cost::CostPart, effect::Taken, filter::Filter};

mod attached;
mod chosen;
mod separated;
mod stack;

use chosen::chosen_for;
pub(super) use paid::filter_names_paid;
use separated::separated;

/// The expressions one instruction holds itself, without those of instructions inside it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Operands<'a> {
    pub players: Option<&'a Players>,
    pub others: Option<&'a Players>,
    pub objects: Option<&'a Objects>,
    pub to: Option<&'a Objects>,
    pub amount: Option<&'a Amount>,
    pub size: Option<&'a Amount>,
    pub filter: Option<&'a Filter>,
    pub also: Option<&'a Filter>,
    pub condition: Option<&'a Condition>,
    /// The recipients and amounts of an [`Effect::DealDamageSplit`]; empty for any other.
    pub parts: &'a [(Recipients, Amount)],
}

impl<'a> Operands<'a> {
    pub(crate) const NONE: Operands<'static> = Operands {
        players: None,
        others: None,
        objects: None,
        to: None,
        amount: None,
        size: None,
        filter: None,
        also: None,
        condition: None,
        parts: &[],
    };

    pub(super) const fn of_players(players: &'a Players) -> Self {
        Operands {
            players: Some(players),
            ..Operands::NONE
        }
    }

    pub(super) const fn of_objects(objects: &'a Objects) -> Self {
        Operands {
            objects: Some(objects),
            ..Operands::NONE
        }
    }

    pub(super) const fn amount(self, amount: &'a Amount) -> Self {
        Operands {
            amount: Some(amount),
            ..self
        }
    }

    const fn objects(self, objects: &'a Objects) -> Self {
        Operands {
            objects: Some(objects),
            ..self
        }
    }

    pub(super) const fn filter(self, filter: Option<&'a Filter>) -> Self {
        Operands { filter, ..self }
    }
}

impl Effect {
    /// The expressions this instruction holds ([`Operands`]).
    #[allow(clippy::too_many_lines)] // A line or five per entry.
    pub const fn operands(&self) -> Operands<'_> {
        match self {
            Effect::Keyword(keyword) => keyword.operands(),
            Effect::PutIntoLibrary { objects, position } => position.operands(objects),
            Effect::Sequence(_)
            | Effect::If { .. }
            | Effect::ChangeRule { .. }
            // A rule, a condition's branches and an ability granted are read apart.
            | Effect::GrantTrigger { player: None, .. }
            | Effect::AdditionalStep(_)
            | Effect::Subgame
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(_)
            | Effect::CumulativeUpkeep
            | Effect::ForEachColor(_)
            | Effect::OneOf(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::Adapt(_)
            | Effect::Choice(
                ChoiceEffect::ChooseSecretly { .. }
                | ChoiceEffect::NoteUnnotedCreatureType
                | ChoiceEffect::CreateOneOf { .. }
                | ChoiceEffect::ChooseUnchosenCardCopy(_)
                | ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
                | ChoiceEffect::ChooseLandOrNonlandRevealUntil
                | ChoiceEffect::ChooseLandOrNonlandRevealUntilAnyOrder
                | ChoiceEffect::ChooseColors
                | ChoiceEffect::GreatestExiledTakesExtraTurn
                | ChoiceEffect::FlipCoinsRange(_)
                | ChoiceEffect::FlipUntilLoss
                | ChoiceEffect::FlipPair { .. }
                | ChoiceEffect::FlipUntilLossOrStop { .. },
            )
            | Effect::RollAgain
            | Effect::ForLinkedPlayer(_)
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
            | Effect::EndTurn
            // The targets its `spec` names are those of the ability's own targeting.
            | Effect::ForEachTarget { .. } => Operands::NONE,
            Effect::OnStack(instruction) => stack::on_stack(instruction),
            Effect::ChangeMana { change, .. } => match change {
                crate::ManaChange::Adds {
                    tapped: crate::Tapped::A(filter) | crate::Tapped::Your(filter),
                    ..
                }
                | crate::ManaChange::Multiplies { tapped: filter, .. }
                | crate::ManaChange::ReplaceIfAtLeast { tapped: filter, .. }
                | crate::ManaChange::AddsChosenColor { source: filter }
                | crate::ManaChange::AddsWhenTappedForChosenColor { tapped: filter } => {
                    Operands::NONE.filter(Some(filter))
                }
                crate::ManaChange::Adds {
                    tapped: crate::Tapped::AttachedTo,
                    ..
                } => Operands::NONE,
            },
            Effect::RestartGame { filter } => Operands::NONE.filter(Some(filter)),
            Effect::MayPayBoundedX { player, max, .. } => Operands {
                players: Some(player),
                amount: Some(max),
                ..Operands::NONE
            },
            Effect::May { player, .. }
            | Effect::ReplaceNextDraw { player, .. }
            | Effect::MayPayAnyLife { player }
            | Effect::MayPayUpTo { player, .. }
            | Effect::DrawUpTo { player, .. }
            | Effect::MayPayAnyTimes { player, .. }
            | Effect::MayPayAnyCounters { player, .. }
            | Effect::ForEachPlayer {
                players: player, ..
            }
            | Effect::FirstWilling(player, ..)
            | Effect::FirstToPay {
                players: player, ..
            }
            | Effect::Repeat { player, .. }
            | Effect::PutAnyOnBottom { player }
            | Effect::Shuffle { player }
            | Effect::DiscardAnyNumberAtRandom { player }
            | Effect::ChangeSpeed { player, .. }
            | Effect::Mana(ManaGain::Choice { player, .. } | ManaGain::Product { player, .. })
            | Effect::CreateTokensTogether(player, _)
            | Effect::GetEmblem { player, .. }
            | Effect::ManifestDread(player)
            | Effect::FlipCoin(player)
            | Effect::WinGame(player)
            | Effect::TakeDesignation { player, .. }
            | Effect::VentureIntoUndercity { player }
            | Effect::Venture { player }
            | Effect::RingTempts(player)
            | Effect::LoseGame(player)
            | Effect::ControlPlayer(player, _)
            | Effect::ExtraTurn(player, _)
            | Effect::NoteLifeTotal(player)
            | Effect::LinkPlayer(player)
            | Effect::ExchangeLife { with: player }
            | Effect::ExchangeLifeBetween(player)
            | Effect::ExchangeZones(crate::ExchangeZones { player, .. }) => {
                Operands::of_players(player)
            }
            Effect::Throw(throw) => Operands::NONE.filter(Some(&throw.onto)),
            Effect::RollDie(crate::Roll {
                player, subtract, ..
            }) => Operands {
                amount: *subtract,
                ..Operands::of_players(player)
            },
            Effect::AttachToPlayer { player, aura: object }
            | Effect::ExchangeLifeAndPower { player, object }
            | Effect::ExchangeLifeAndToughness { player, object } => Operands {
                players: Some(player),
                ..Operands::of_objects(object)
            },
            Effect::ChooseValue { player, among, .. } => Operands::of_players(player).filter(*among),
            Effect::CopySpell { spells, count, .. } => Operands::of_objects(spells).amount(count),
            Effect::LoseLifeUnlessEach { players, times, .. } => {
                Operands::of_players(players).amount(times)
            }
            Effect::Unless { player, cost, .. }
            | Effect::UnlessAny {
                players: player,
                cost,
                ..
            }
            | Effect::MayPay { player, cost }
            | Effect::EachMayPay {
                players: player,
                cost,
                ..
            } => {
                let operands = Operands::of_players(player).filter(chosen_for(cost));
                match cost.parts() {
                    [
                        CostPart::GenericFor(amount)
                        | CostPart::LifeFor(amount)
                        | CostPart::PayCountersFor(_, amount),
                    ] => {
                        operands.amount(amount)
                    }
                    _ => operands,
                }
            }
            Effect::ChooseRandomUpTo { among, count } => Operands::of_objects(among).amount(count),
            Effect::WithSavedCount(count, _) => Operands::NONE.amount(count),
            Effect::ChooseAtRandom(objects)
            | Effect::ChooseFor(objects)
            | Effect::ForEachObject { objects, .. }
            | Effect::Counter(objects)
            | Effect::CounterInto {
                spells: objects, ..
            }
            | Effect::Destroy { objects, .. }
            | Effect::Regenerate(objects)
            | Effect::RemoveAllDamage(objects)
            | Effect::Tap(objects)
            | Effect::Untap(objects)
            | Effect::SkipNextUntap(objects)
            | Effect::Unattach(objects)
            | Effect::ReattachAura { aura: objects }
            | Effect::PutOneOfEachTriggeredCounterKind(objects)
            | Effect::AddCounterKinds { objects, .. }
            | Effect::ExiledInstead { objects, .. }
            | Effect::PhaseOut(objects)
            | Effect::PhaseOutUntilThisLeaves(objects)
            | Effect::Goad(objects)
            | Effect::SetPrepared { objects, .. }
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
            | Effect::Transform(objects)
            | Effect::Flip(objects)
            | Effect::BecomeBlocked(objects)
            | Effect::ReturnFlipped(objects)
            | Effect::TurnFaceUp(objects)
            | Effect::TurnFaceDown(objects)
            | Effect::Doors { rooms: objects, .. }
            | Effect::Reveal(objects)
            | Effect::GainGraveyardCast { objects, .. }
            | Effect::GrantCardAbility(crate::effect::CardGrant { cards: objects, .. })
            | Effect::Explore(objects)
            | Effect::Mutate(objects)
            | Effect::ModifyByChoice(crate::effect::ByChoice { objects, .. })
            | Effect::ChangeText { objects, .. }
            | Effect::RemoveAllCounters(objects)
            | Effect::AddCounterOfChoice { objects, .. }
            | Effect::AddRandomMissingCounter { objects, .. }
            | Effect::DistributeCounters { objects, .. }
            | Effect::AddCountersUpTo { objects, .. }
            | Effect::DoubleCounters { objects, .. }
            | Effect::DealDamageToThemselves(objects)
            | Effect::DealDamageByEach(objects, ..) => Operands::of_objects(objects),
            // A duration can name an attachment too, or a filter ("as long as it is enchanted").
            Effect::Modify {
                objects, duration, ..
            } => Operands {
                to: if let crate::Duration::WhileAttachedToIt(attachment) = duration {
                    Some(attachment)
                } else {
                    None
                },
                filter: if let crate::Duration::WhileAffectedMatches(filter) = duration {
                    Some(filter)
                } else {
                    None
                },
                ..Operands::of_objects(objects)
            },
            // This object, and the partner it melds with.
            Effect::Meld(partner) | Effect::MeldAttacking(partner) => Operands::of_objects(&Objects::This).filter(Some(partner)),
            // The player who will control the permanents.
            Effect::Manifest(super::Manifest {
                player, cards, ..
            }) => Operands {
                players: Some(player),
                ..Operands::of_objects(cards)
            },
            Effect::ReturnTransformed {
                cards: objects,
                under,
                ..
            }
            | Effect::PutOntoBattlefield(PutOnto { objects, under, .. }) => Operands {
                others: under.as_ref(),
                ..Operands::of_objects(objects)
            },
            Effect::ReturnTransformedAttached(attached) => attached.operands(),
            Effect::PutOntoAttached {
                put: PutOnto { objects, under, .. },
                host,
            } => Operands {
                others: under.as_ref(),
                ..Operands::of_objects(objects).filter(Some(host))
            },
            Effect::DealDamageSplit { from, parts } => Operands {
                parts,
                ..Operands::of_objects(from)
            },
            Effect::DamageTargetAndCreatures { index, .. } => attached::target_and_creatures(*index),
            Effect::ReplaceDamage {
                matching, rewrite, ..
            } => attached::replaced_damage(matching, rewrite),
            Effect::ReplaceUntil { replacement, .. } => Operands {
                objects: replacement.lasting_original(),
                ..Operands::NONE
            }
            .filter(replacement.lasting_objects()),
            Effect::GrantTrigger {
                player: Some(players),
                ..
            } => Operands {
                players: Some(players),
                ..Operands::NONE
            },
            Effect::AdditionalStepPhases(_, amount) => Operands {
                amount: Some(amount),
                ..Operands::NONE
            },
            Effect::DealDamageFromExcess { from, to, amount } | Effect::DealDamageFrom { from, to, amount } => Operands {
                to: match *to {
                    Recipients::Permanents(objects)
                    | Recipients::AttackedBy(objects)
                    | Recipients::Both(_, objects) => Some(objects),
                    Recipients::Players(_)
                    | Recipients::PlayersWho(..)
                    | Recipients::RandomOpponent
                    | Recipients::TargetAndCreatures(_) => None,
                },
                players: match *to {
                    Recipients::Players(players)
                    | Recipients::Both(players, _)
                    | Recipients::PlayersWho(players, _) => Some(players),
                    Recipients::Permanents(_)
                    | Recipients::AttackedBy(_)
                    | Recipients::RandomOpponent
                    | Recipients::TargetAndCreatures(_) => None,
                },
                ..Operands::of_objects(from).amount(amount)
            },
            Effect::Attach { objects, to }
            | Effect::MoveCounter {
                from: objects, to, ..
            }
            | Effect::MoveOneOfEachMissingCounter { from: objects, to }
            | Effect::MoveSomeCounters { from: objects, to }
            | Effect::PutCountersOf { from: objects, to }
            | Effect::AddCountersToBoth {
                first: objects,
                second: to,
                ..
            }
            | Effect::ExchangeControl(objects, to)
            | Effect::Fight(objects, to)
            | Effect::MutualDamage { first: objects, second: to, .. }
            | Effect::BecomeCopy {
                objects, of: to, ..
            } => Operands {
                to: Some(to),
                ..Operands::of_objects(objects)
            },
            Effect::EquipPlaneswalker(to) => Operands {
                to: Some(to),
                ..Operands::of_objects(&Objects::This)
            },
            // The source is the permanent it acts on, which no operand names.
            Effect::Monstrosity(count) => Operands::NONE.amount(count),
            Effect::Draw { player, count }
            | Effect::Discard { player, count }
            | Effect::DiscardUpTo { player, count }
            | Effect::DiscardAtRandom { player, count }
            | Effect::Mill { player, count }
            | Effect::Scry { player, count }
            | Effect::Surveil { player, count }
            | Effect::PutBack { player, count }
            | Effect::GainLife {
                player,
                amount: count,
            }
            | Effect::LoseLife {
                player,
                amount: count,
            }
            | Effect::SetLife { player, to: count }
            | Effect::CreateTokens {
                player,
                count,
                arrival: Arrival {
                    attacking: None | Some(Attacking::WhatCostAttacked),
                    ..
                },
                ..
            }
            | Effect::Amass { player, count, .. }
            | Effect::Mana(ManaGain::OfKind {
                player,
                amount: count,
                ..
            } | ManaGain::Kept {
                player,
                amount: count,
                ..
            } | ManaGain::KeptRestricted {
                player,
                amount: count,
                ..
            } | ManaGain::OfOneColor {
                player,
                amount: count,
                ..
            } | ManaGain::InAnyCombination {
                player,
                amount: count,
                ..
            }) => Operands::of_players(player).amount(count),
            Effect::DealDamageToPlayerOrPlaneswalker { player, amount }
            | Effect::Mana(ManaGain::RestrictedCombination { player, amount, .. }) => {
                Operands::of_players(player).amount(amount)
            }
            Effect::Mana(ManaGain::TwoColors(mana)) => Operands::of_players(&mana.player),
            Effect::Mana(ManaGain::InAnyCombinationOf(mana)) => Operands::of_players(&mana.player)
                .objects(&mana.colors_of)
                .amount(&mana.count),
            Effect::Mana(ManaGain::KeptInColors(mana)) => {
                Operands::of_players(&mana.player).amount(&mana.amount)
            }
            Effect::CreateSizedTokens(sized) => Operands {
                size: Some(&sized.size),
                ..Operands::of_players(&sized.player).amount(&sized.count)
            },
            Effect::Bring(bring) => bring.operands(),
            Effect::CreateTokensWithCounters(made) => Operands {
                size: Some(&made.counters),
                ..Operands::of_players(&made.player).amount(&made.count)
            },
            Effect::CreateTokensBlocking(made) => Operands::of_players(&made.player)
                .objects(&made.blocking)
                .amount(&made.count),
            Effect::CreateTokens {
                player,
                count,
                arrival:
                    Arrival {
                        attacking: Some(Attacking::ThatPlayer),
                        ..
                    },
                ..
            } => Operands {
                others: Some(&Players::ThatPlayer),
                ..Operands::of_players(player).amount(count)
            },
            Effect::CreateTokens {
                player,
                count,
                arrival:
                    Arrival {
                        attacking: Some(Attacking::Players(attacking)),
                        ..
                    },
                ..
            } => Operands {
                others: Some(attacking.players()),
                ..Operands::of_players(player).amount(count)
            },
            Effect::ShuffleInto {
                player,
                cards: objects,
            }
            | Effect::ShuffleTogether {
                players: player,
                cards: objects,
            }
            | Effect::PermitCast {
                player,
                cards: objects,
                ..
            }
            | Effect::PermitCastFreeFor {
                player,
                cards: objects,
                ..
            }
            | Effect::LookAt {
                player,
                cards: objects,
            }
            | Effect::Choose {
                player,
                among: objects,
                ..
            } => Operands::of_players(player).objects(objects),
            Effect::ChooseCards {
                player,
                among,
                count,
                ..
            } => Operands::of_players(player).objects(among).amount(count),
            Effect::Keep(KeepEffect::ByPower { players, among, .. } | KeepEffect::Exactly { players, among, .. } | KeepEffect::ByType { players, among, .. } | KeepEffect::DestroyRestByType { players, among, .. })
            | Effect::Choice(
                ChoiceEffect::ChooseForEachPlayer { players, among, .. }
                | ChoiceEffect::ChooseOneForEachPlayer { players, among, .. }
                | ChoiceEffect::PutCounterSacrificeRest { players, among, .. }
                | ChoiceEffect::ChooseCardInEachGraveyard { players, among, .. },
            ) => Operands::of_players(players).filter(Some(among)),
            Effect::Choice(
                c @ (ChoiceEffect::RevealForDestroyed { .. }
                | ChoiceEffect::SacrificeByFilters { .. }
                | ChoiceEffect::ChooseByTypeSacrificeRest { .. }
                | ChoiceEffect::DealDividedDamage { .. }
                | ChoiceEffect::ChooseUntilUnpaid { .. }
                | ChoiceEffect::MayRevealAnyNumberFromHand { .. }
                | ChoiceEffect::RevealHandAndTopChooseBottom { .. }
                | ChoiceEffect::BalanceToFewest
                | ChoiceEffect::KeepAmountSacrificeRest { .. }
                | ChoiceEffect::KeepInHandDiscardRest { .. }
                | ChoiceEffect::ExchangeChosenControl { .. }
                | ChoiceEffect::CreateCopiesForControllers { .. }
                | ChoiceEffect::CreateCopyOfOne { .. }
                | ChoiceEffect::BidLife
                | ChoiceEffect::RedistributeLifeTotals
                | ChoiceEffect::AlternateExileFromHand { .. }
                | ChoiceEffect::KeepInGraveyardExileRest { .. }
                | ChoiceEffect::SacrificeInChosenOrder { .. }
                | ChoiceEffect::ChooseOneOfEach { .. }
                | ChoiceEffect::NameCardOpponentGuessesInHand { .. }
                | ChoiceEffect::PutChosenCounterKind { .. }
                | ChoiceEffect::ExileOneOfOwn { .. }
                | ChoiceEffect::GuessChosenManaValue { .. }
                | ChoiceEffect::OneOfBy { .. }
                | ChoiceEffect::SeparatePermanentsRandom { .. }
                | ChoiceEffect::EachPlayerSecretlyChoosesNumber
                | ChoiceEffect::EachPlayerRevealsSecretNumber
                | ChoiceEffect::ReturnOneOf { .. }
                | ChoiceEffect::EachPlayerChoosesCreatureType { .. }
                | ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { .. }),
            ) => chosen::held(c),
            Effect::Choice(ChoiceEffect::ChooseOwnedFrom {
                from,
                owners,
                filter,
            }) => Operands::of_players(owners)
                .objects(from)
                .filter(Some(filter)),
            Effect::Choice(ChoiceEffect::RevealUntilCapped(capped)) => {
                Operands::of_players(&capped.player)
                    .filter(Some(&capped.filter))
                    .amount(&capped.cards)
            }
            Effect::Choice(ChoiceEffect::FlipUntilAllHeads { with, .. }) => {
                Operands::of_players(with)
            }
            Effect::Choice(ChoiceEffect::Vote { .. }) => Operands::of_players(&Players::EachPlayer),
            Effect::Choice(ChoiceEffect::DraftExiled { .. }) => {
                Operands::of_objects(&Objects::ExiledThisWay)
            }
            Effect::Choice(ChoiceEffect::FlipCoinEachPlayer { players }) => {
                Operands::of_players(players)
            }
            Effect::Choice(
                ChoiceEffect::RemoveAnyCountersAmong { among: on, .. }
                | ChoiceEffect::FlipCoinForEach { among: on }
                | ChoiceEffect::PutOrRemoveCounter { on, .. }
                | ChoiceEffect::AdjustEachCounterKind { on }
                | ChoiceEffect::ReturnEitherFace(on)
                | ChoiceEffect::ControlAtRandom(on) | ChoiceEffect::DistributeControlToOpponents(on)
                | ChoiceEffect::AddManaCostOf(on)
                | ChoiceEffect::ModifyOneOf { objects: on, .. },
            ) => Operands::of_objects(on),
            Effect::Choice(ChoiceEffect::PutEachKindAmong { among, onto }) => {
                Operands::of_objects(among).objects(onto)
            }
            Effect::Choice(
                ChoiceEffect::MoveAnyNumber { from, to, .. }
                | ChoiceEffect::DistributeMovedCounters { from, to, .. }
                | ChoiceEffect::MoveCountersAmong { from, to, .. },
            ) => Operands::of_objects(from).objects(to),
            Effect::Choice(
                ChoiceEffect::AddEachCounterKind { to }
                | ChoiceEffect::DuplicateCounterKind { to }
                | ChoiceEffect::AddOrRemoveCounterKind { to },
            ) => chosen::to_recipients(to),
            Effect::Choice(ChoiceEffect::SeparatePermanents {
                whose,
                among,
                chooser,
                ..
            }) => Operands {
                others: Some(chooser),
                ..Operands::of_players(whose).filter(Some(among))
            },
            Effect::Choice(choice @ ChoiceEffect::SeparateObjects { .. }) => separated(choice),
            Effect::SacrificeChosen {
                player,
                filter,
                count,
                ..
            }
            | Effect::RevealUntilCounted {
                player,
                filter,
                count,
                ..
            } => Operands::of_players(player)
                .filter(Some(filter))
                .amount(count),
            Effect::MayCast {
                player,
                card,
                free_below,
                ..
            } => Operands {
                amount: free_below.as_ref(),
                ..Operands::of_players(player).objects(card)
            },
            Effect::MayCastUpTo { player, cards, .. } => {
                Operands::of_players(player).objects(cards)
            }
            Effect::DistributeCountersBy { objects, count, .. } => Operands {
                amount: Some(count),
                ..Operands::of_objects(objects)
            },
            Effect::Discover { player, value, .. } => Operands::of_players(player).amount(value),
            Effect::RevealUntil { player, filter, then } => Operands {
                also: super::Revealed::sorts(*then),
                ..Operands::of_players(player).filter(Some(filter))
            },
            Effect::Keep(KeepEffect::UpTo { player, filter, .. }) => {
                Operands::of_players(player).filter(Some(filter))
            }
            Effect::ExileUntil {
                player, matching, ..
            } => match matching {
                super::ExileMatch::Card { filter, below } => Operands {
                    amount: below.as_ref(),
                    ..Operands::of_players(player).filter(Some(filter))
                },
                super::ExileMatch::Cards { filter, count } => {
                    (Operands::of_players(player).amount(count)).filter(Some(filter))
                }
                super::ExileMatch::SharesTypeWithTriggeringSpell
                | super::ExileMatch::TotalManaValue(_) => Operands::of_players(player),
            },
            Effect::Dig {
                player,
                library,
                look,
                take,
                ..
            } => Operands {
                // The player who may take one of the exiled cards acts too.
                others: if let Taken::ExileThenShare { chooser, .. } = take {
                    Some(chooser)
                } else {
                    *library
                },
                condition: match take {
                    Taken::PutIf { condition, .. } => Some(condition),
                    Taken::None
                    | Taken::Choose(_)
                    | Taken::ChooseLooked(_)
                    | Taken::ChooseRevealed(_)
                    | Taken::ChooseThen(..)
                    | Taken::ChooseThenRevealed(..)
                    | Taken::ChooseElse(..)
                    | Taken::ChooseTotal(_)
                    | Taken::MayTakeRevealed(_)
                    | Taken::RevealAllMatching { .. }
                    | Taken::RandomRevealed { .. }
                    | Taken::MayCastFreeBelow(_)
                    | Taken::MayCastFree
                    | Taken::RevealMayCastBelowOrHand(_)
                    | Taken::ExileThenShare { .. }
                    | Taken::RevealMayCastFreeAtMost(_)
                    | Taken::OneOfEach(..)
                    | Taken::OneOfEachLooked(_)
                    | Taken::OneOfEachType
                    | Taken::OneOfEachColorPair
                    | Taken::OneOfEachCastNoncreatureType
                    | Taken::ExiledOneOfEachType
                    | Taken::IntoHand(_)
                    | Taken::Alternate { .. }
                    | Taken::FaceDownPile { .. }
                    | Taken::RevealedPiles { .. }
                    | Taken::OneFromRevealedPileRestBottom { .. }
                    | Taken::SeparatedBy { .. }
                    | Taken::OpponentSeparatesPiles
                    | Taken::ExiledPiles { .. }
                    | Taken::ChooseAmount(..)
                    | Taken::FaceDown(_) => None,
                },
                size: if let Taken::IntoHand(amount)
                | Taken::MayCastFreeBelow(amount)
                | Taken::RevealMayCastBelowOrHand(amount)
                | Taken::RevealMayCastFreeAtMost(amount)
                | Taken::ChooseAmount(_, amount) = take
                {
                    Some(*amount)
                } else {
                    None
                },
                also: first_taken_of(take),
                ..Operands::of_players(player)
                    .amount(look)
                    .filter(taken_of(take))
            },
            Effect::Fateseal {
                player,
                library,
                count,
            } => Operands {
                others: Some(library),
                ..Operands::of_players(player).amount(count)
            },
            Effect::Wish { filter } => Operands::of_players(&Players::You).filter(Some(filter)),
            Effect::Search {
                player,
                filter,
                count,
                found,
            } => Operands {
                condition: found.condition(),
                size: found.counters(),
                others: found.attached_to(),
                ..Operands::of_players(player)
                    .amount(count)
                    .filter(Some(filter))
            },
            Effect::SearchZones {
                searcher,
                owner,
                filter,
                count,
                found,
                ..
            } => Operands {
                others: Some(owner),
                size: found.counters(),
                ..Operands::of_players(searcher)
                    .amount(count)
                    .filter(Some(filter))
            },
            Effect::DealDamage { to, amount }
            | Effect::DealDamageExcess { to, amount }
            | Effect::DealDamageUnpreventable { to, amount } => to.operands().amount(amount),
            Effect::RemoveAllCountersFrom(from) => from.operands(),
            Effect::PreventDamage { to, from, prevention: p, .. } => p.operands(to).filter(*from),
            Effect::CreateCopies {
                player,
                of: objects,
                count,
                arrival:
                    Arrival {
                        attacking: Some(Attacking::ThatPlayer),
                        ..
                    },
                ..
            } => Operands {
                others: Some(&Players::ThatPlayer),
                ..Operands::of_players(player).objects(objects).amount(count)
            },
            Effect::CreateCopies {
                player,
                of: objects,
                count,
                arrival:
                    Arrival {
                        attached_to: Some(host),
                        ..
                    },
                ..
            } => Operands {
                to: Some(host),
                ..Operands::of_players(player).objects(objects).amount(count)
            },
            Effect::CreateCopies {
                player,
                of: objects,
                count,
                ..
            }
            | Effect::UntapUpTo {
                player,
                count,
                permanents: objects,
            } => Operands::of_players(player).objects(objects).amount(count),
            Effect::AddPlayerCounters { player, count, .. }
            | Effect::RemovePlayerCounters { player, count, .. } => {
                Operands::of_players(player).amount(count)
            }
            Effect::AddCounters { objects, count, .. }
            | Effect::EntersWithAdditional {
                spells: objects,
                count,
                ..
            }
            | Effect::Earthbend {
                target: objects,
                count,
            }
            | Effect::RemoveCounters { objects, count, .. } => {
                Operands::of_objects(objects).amount(count)
            }
            Effect::Reflexive {
                carrying, object, ..
            } => Operands {
                amount: carrying.as_ref().copied(),
                ..match object {
                    Some(object) => Operands::of_objects(object),
                    None => Operands::NONE,
                }
            },
            Effect::Delay {
                carrying,
                object,
                player,
                ..
            } => Operands {
                amount: carrying.as_ref(),
                players: player.as_ref(),
                ..match object {
                    Some(object) => Operands::of_objects(object),
                    None => Operands::NONE,
                }
            },
        }
    }
}

mod paid;
