//! The operands of an instruction: the expressions it holds, whichever entry it is.
//!
//! What is asked of every expression of a definition (does it name a target the ability
//! lacks, which filters does it hold, does it read what a cost took) is asked the same way
//! of every entry. [`Effect::operands`] is the one place that says which expressions an
//! entry holds, so a new entry is listed once and each such walk reads it.

use super::taken_filters::{first_taken_of, taken_of};
use crate::PutOnto;
use crate::cost::{Chosen, Cost, CostPart};
use crate::effect::{
    Amount, Arrival, Attacking, Branches, Condition, Effect, Objects, Players, Recipients, Taken,
};
use crate::filter::Filter;

/// The expressions one instruction holds. An instruction that holds other instructions
/// ([`Effect::Sequence`], [`Effect::If`], [`Effect::May`], [`Effect::Unless`],
/// [`Effect::ForEachPlayer`]) has here only its own: theirs are their own.
#[derive(Clone, Copy, Debug, Default)]
pub struct Operands<'a> {
    /// The players who do it or have it done to them.
    pub players: Option<&'a Players>,
    /// A second set of players, as the players whose library another looks at.
    pub others: Option<&'a Players>,
    pub objects: Option<&'a Objects>,
    /// A second set of objects, as the creature an Equipment is attached to.
    pub to: Option<&'a Objects>,
    pub amount: Option<&'a Amount>,
    /// A second amount, as the size of the X/X tokens [`Effect::CreateSizedTokens`] creates or
    /// the counters [`Effect::CreateTokensWithCounters`] puts.
    pub size: Option<&'a Amount>,
    pub filter: Option<&'a Filter>,
    /// A second filter, as the first of a look's two picks where it names a kind of card.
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

    const fn of_players(players: &'a Players) -> Self {
        Operands {
            players: Some(players),
            ..Operands::NONE
        }
    }

    const fn of_objects(objects: &'a Objects) -> Self {
        Operands {
            objects: Some(objects),
            ..Operands::NONE
        }
    }

    const fn amount(self, amount: &'a Amount) -> Self {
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

    const fn filter(self, filter: Option<&'a Filter>) -> Self {
        Operands { filter, ..self }
    }

    /// Whether any of them reads what a cost took ([`Objects::Paid`]).
    pub const fn names_paid(&self) -> bool {
        let players = match self.players {
            Some(players) => players.names_paid(),
            None => false,
        };
        let others = match self.others {
            Some(players) => players.names_paid(),
            None => false,
        };
        let objects = match self.objects {
            Some(objects) => objects.names_paid(),
            None => false,
        } || match self.to {
            Some(objects) => objects.names_paid(),
            None => false,
        };
        let amount = match self.amount {
            Some(amount) => amount.names_paid(),
            None => false,
        };
        // "Mana value equal to 1 plus the sacrificed artifact's mana value".
        let amount = amount
            || match self.filter {
                Some(filter) => match filter.reads_amount() {
                    Some(amount) => amount.names_paid(),
                    None => false,
                },
                None => false,
            };
        let condition = match self.condition {
            Some(condition) => condition.names_paid(),
            None => false,
        };
        let mut parts = false;
        let mut i = 0;
        while i < self.parts.len() {
            let (to, amount) = &self.parts[i];
            let recipients = to.operands();
            parts = parts || amount.names_paid() || recipients.names_paid();
            i += 1;
        }
        players || others || objects || amount || condition || parts
    }
}

impl Recipients {
    /// The players and the permanents it names.
    pub const fn operands(&self) -> Operands<'_> {
        match self {
            Recipients::Players(players) => Operands::of_players(players),
            Recipients::Permanents(objects) => Operands::of_objects(objects),
            Recipients::Both(players, objects) => Operands::of_players(players).objects(objects),
            Recipients::PlayersWho(players, condition) => Operands {
                condition: Some(condition),
                ..Operands::of_players(players)
            },
        }
    }
}

/// The filter of the objects a cost is paid with, where it is such a cost: what an
/// [`Effect::Unless`] may have its player discard, or an [`Effect::MayPay`] may have its player
/// tap. Of a choice of costs, as forage is, the one that says which objects pay it: a Food.
const fn chosen_for(cost: &Cost) -> Option<&Filter> {
    match cost.parts() {
        [CostPart::Chosen(_, Chosen { filter, .. })] => Some(filter),
        [CostPart::OneOf(costs)] => chosen_among(costs),
        _ => None,
    }
}

/// [`chosen_for`] of a choice of `costs`, the first that names the objects that pay it.
#[cold]
#[inline(never)]
const fn chosen_among(costs: &[Cost]) -> Option<&Filter> {
    let mut i = 0;
    while i < costs.len() {
        if let Some(filter) = chosen_for(&costs[i])
            && !matches!(filter, Filter::Any)
        {
            return Some(filter);
        }
        i += 1;
    }
    None
}

impl Effect {
    /// The expressions this instruction holds ([`Operands`]).
    #[allow(clippy::too_many_lines)] // A line or five per entry.
    pub const fn operands(&self) -> Operands<'_> {
        match self {
            Effect::Keyword(keyword) => keyword.operands(),
            // Its rule is the ability's own (`Ability::rule`).
            Effect::Sequence(_)
            | Effect::If { .. }
            | Effect::ChangeRule { .. }
            // Its condition is read where the instruction's branches are walked.
            // Its ability's expressions are that ability's own.
            | Effect::GrantTrigger { player: None, .. }
            | Effect::AdditionalStep(_)
            | Effect::Subgame
            | Effect::AdditionalPhases { .. }
            | Effect::CumulativeUpkeep
            | Effect::ForEachColor(_)
            | Effect::OneOf(_)
            | Effect::OnStack(crate::StackEffect::Ward)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::Adapt(_)
            | Effect::Choice(
                crate::ChoiceEffect::ChooseSecretly { .. }
                | crate::ChoiceEffect::NoteUnnotedCreatureType
                | crate::ChoiceEffect::CreateOneOf { .. }
                | crate::ChoiceEffect::ChooseLandOrNonlandOpponentGuesses,
            )
            | Effect::EndTurn => Operands::NONE,
            Effect::OnStack(crate::StackEffect::ChangeTargets { of, how }) => Operands {
                to: match how {
                    crate::TargetChange::ChangeOneTo(to) => Some(to),
                    crate::TargetChange::ChangeTheTarget | crate::TargetChange::ChooseNew => None,
                },
                ..Operands::of_objects(of)
            },
            Effect::OnStack(
                crate::StackEffect::GainControl { of: spells }
                | crate::StackEffect::GainsRebound(spells)
                | crate::StackEffect::PlotAsResolves(spells),
            ) => Operands::of_objects(spells),
            Effect::ChangeMana { change, .. } => match change {
                crate::ManaChange::Adds {
                    tapped: crate::Tapped::A(filter) | crate::Tapped::Your(filter),
                    ..
                }
                | crate::ManaChange::Multiplies { tapped: filter, .. }
                | crate::ManaChange::ReplaceIfAtLeast { tapped: filter, .. } => {
                    Operands::NONE.filter(Some(filter))
                }
                crate::ManaChange::Adds {
                    tapped: crate::Tapped::AttachedTo,
                    ..
                } => Operands::NONE,
            },
            Effect::RestartGame { filter } => Operands::NONE.filter(Some(filter)),
            Effect::May { player, .. }
            | Effect::MayPayAnyLife { player }
            | Effect::MayPayUpTo { player, .. }
            | Effect::MayPayAnyCounters { player, .. }
            | Effect::ForEachPlayer {
                players: player, ..
            }
            | Effect::Repeat { player, .. }
            | Effect::PutAnyOnBottom { player }
            | Effect::Shuffle { player }
            | Effect::ChangeSpeed { player, .. }
            | Effect::AddMana { player, .. }
            | Effect::AddProduct { player, .. }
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
            | Effect::ExchangeLife { with: player } => Operands::of_players(player),
            Effect::RollDie(crate::Roll { player, .. }) => Operands::of_players(player),
            Effect::ChooseValue { player, among, .. } => Operands::of_players(player).filter(*among),
            Effect::CopySpell { spells, count, .. } => Operands::of_objects(spells).amount(count),
            Effect::LoseLifeUnlessEach { players, times, .. } => {
                Operands::of_players(players).amount(times)
            }
            Effect::Unless { player, cost, .. }
            | Effect::MayPay { player, cost }
            | Effect::EachMayPay {
                players: player,
                cost,
                ..
            } => {
                let operands = Operands::of_players(player).filter(chosen_for(cost));
                match cost.parts() {
                    [CostPart::GenericFor(amount) | CostPart::PayCountersFor(_, amount)] => {
                        operands.amount(amount)
                    }
                    _ => operands,
                }
            }
            Effect::ChooseAtRandom(objects)
            | Effect::ChooseFor(objects)
            | Effect::ForEachObject { objects, .. }
            | Effect::Counter(objects)
            | Effect::CounterInto {
                spells: objects, ..
            }
            | Effect::Destroy { objects, .. }
            | Effect::Regenerate(objects)
            | Effect::Tap(objects)
            | Effect::Untap(objects)
            | Effect::SkipNextUntap(objects)
            | Effect::Unattach(objects)
            | Effect::PutOneOfEachTriggeredCounterKind(objects)
            | Effect::AddCounterKinds { objects, .. }
            | Effect::ExiledInstead { objects, .. }
            | Effect::PhaseOut(objects)
            | Effect::Goad(objects)
            | Effect::SetPrepared { objects, .. }
            | Effect::Exile(objects)
            | Effect::Airbend(objects)
            | Effect::DiscardCards(objects)
            | Effect::ExileUntilThisLeaves(objects)
            | Effect::ExileLinked(objects)
            | Effect::Sacrifice(objects)
            | Effect::ReturnToHand(objects)
            | Effect::PutIntoGraveyard(objects)
            | Effect::ReturnToBattlefield(objects)
            | Effect::Transform(objects)
            | Effect::Flip(objects)
            | Effect::TurnFaceUp(objects)
            | Effect::TurnFaceDown(objects)
            | Effect::Doors { rooms: objects, .. }
            | Effect::Reveal(objects)
            | Effect::GainGraveyardCast { objects, .. }
            | Effect::GrantCardAbility(crate::effect::CardGrant { cards: objects, .. })
            | Effect::PutIntoLibrary { objects, .. }
            | Effect::Explore(objects)
            | Effect::Mutate(objects)
            | Effect::ModifyByChoice(crate::effect::ByChoice { objects, .. })
            | Effect::ChangeText { objects, .. }
            | Effect::RemoveAllCounters(objects)
            | Effect::AddCounterOfChoice { objects, .. }
            | Effect::DistributeCounters { objects, .. }
            | Effect::AddCountersUpTo { objects, .. }
            | Effect::DoubleCounters { objects, .. } => Operands::of_objects(objects),
            // "For as long as that Aura is attached to it" names the attachment too.
            Effect::Modify {
                objects, duration, ..
            } => Operands {
                to: if let crate::Duration::WhileAttachedToIt(attachment) = duration {
                    Some(attachment)
                } else {
                    None
                },
                ..Operands::of_objects(objects)
            },
            // This object, and the partner it melds with.
            Effect::Meld(partner) => Operands::of_objects(&Objects::This).filter(Some(partner)),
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
            // The permanents are those the same player controls or those of a kind that asks only
            // what they are, which the definition check requires and the damage rules read, so no
            // filter of theirs is listed.
            Effect::ReplaceDamage { matching, .. } => match &matching.to {
                Some(
                    Recipients::Players(players)
                    | Recipients::Both(players, _)
                    | Recipients::PlayersWho(players, _),
                ) => Operands {
                    players: Some(players),
                    ..Operands::NONE
                },
                Some(Recipients::Permanents(_)) | None => Operands::NONE,
            }
            .filter(Some(&matching.source)),
            Effect::ReplaceUntil { replacement, .. } => Operands::NONE.filter(
                if let crate::Replaced::PutInto(filter, _)
                | crate::Replaced::Counters {
                    objects: filter, ..
                } = replacement.replaces
                {
                    Some(filter)
                } else {
                    None
                },
            ),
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
            Effect::DealDamageFrom { from, to, amount } => Operands {
                to: match *to {
                    Recipients::Permanents(objects) | Recipients::Both(_, objects) => {
                        Some(objects)
                    }
                    Recipients::Players(_) | Recipients::PlayersWho(..) => None,
                },
                players: match *to {
                    Recipients::Players(players)
                    | Recipients::Both(players, _)
                    | Recipients::PlayersWho(players, _) => Some(players),
                    Recipients::Permanents(_) => None,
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
            | Effect::BecomeCopy {
                objects, of: to, ..
            } => Operands {
                to: Some(to),
                ..Operands::of_objects(objects)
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
            | Effect::AddManaOfKind {
                player,
                amount: count,
                ..
            }
            | Effect::AddManaKept {
                player,
                amount: count,
                ..
            }
            | Effect::AddManaKeptRestricted {
                player,
                amount: count,
                ..
            }
            | Effect::AddManaOfOneColor {
                player,
                amount: count,
                ..
            }
            | Effect::AddManaInAnyCombination {
                player,
                amount: count,
                ..
            } => Operands::of_players(player).amount(count),
            Effect::AddManaInAnyCombinationOf(mana) => Operands::of_players(&mana.player)
                .objects(&mana.colors_of)
                .amount(&mana.count),
            Effect::CreateSizedTokens(sized)
            | Effect::Bring(super::Bring::SizedTokensArriving(sized, _)) => Operands {
                size: Some(&sized.size),
                ..Operands::of_players(&sized.player).amount(&sized.count)
            },
            Effect::Bring(super::Bring::SearchZonesOrOutside { filter }) => {
                Operands::of_players(&Players::You).filter(Some(filter))
            }
            Effect::CreateTokensWithCounters(made) => Operands {
                size: Some(&made.counters),
                ..Operands::of_players(&made.player).amount(&made.count)
            },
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
            Effect::KeepByPowerSacrificeRest { players, among, .. }
            | Effect::KeepByTypeSacrificeRest { players, among, .. }
            | Effect::Choice(
                crate::ChoiceEffect::ChooseForEachPlayer { players, among, .. }
                | crate::ChoiceEffect::ChooseOneForEachPlayer { players, among, .. }
                | crate::ChoiceEffect::ChooseCardInEachGraveyard { players, among, .. },
            ) => {
                Operands::of_players(players).filter(Some(among))
            }
            Effect::Choice(crate::ChoiceEffect::PutOrRemoveCounter { on, .. }) => {
                Operands::of_objects(on)
            }
            Effect::Choice(crate::ChoiceEffect::SeparatePermanents {
                whose,
                among,
                chooser,
                ..
            }) => Operands {
                others: Some(chooser),
                ..Operands::of_players(whose).filter(Some(among))
            },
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
            Effect::RevealUntil { player, filter, .. }
            | Effect::Bring(super::Bring::ExileUntilCastOne { player, filter, .. }) => {
                Operands::of_players(player).filter(Some(filter))
            }
            Effect::ExileUntil {
                player, matching, ..
            } => match matching {
                super::ExileMatch::Card { filter, below } => Operands {
                    amount: below.as_ref(),
                    ..Operands::of_players(player).filter(Some(filter))
                },
                super::ExileMatch::SharesTypeWithTriggeringSpell => Operands::of_players(player),
            },
            Effect::Dig {
                player,
                library,
                look,
                take,
                ..
            } => Operands {
                others: *library,
                condition: match take {
                    Taken::PutIf { condition, .. } => Some(condition),
                    Taken::None
                    | Taken::Choose(_)
                    | Taken::ChooseLooked(_)
                    | Taken::ChooseRevealed(_)
                    | Taken::ChooseThen(..)
                    | Taken::ChooseThenRevealed(..)
                    | Taken::ChooseElse(..)
                    | Taken::MayTakeRevealed(_)
                    | Taken::MayCastFreeBelow(_)
                    | Taken::OneOfEach(..)
                    | Taken::OneOfEachType
                    | Taken::OneOfEachCastNoncreatureType
                    | Taken::ExiledOneOfEachType
                    | Taken::IntoHand(_)
                    | Taken::Alternate { .. }
                    | Taken::FaceDownPile { .. }
                    | Taken::RevealedPiles { .. }
                    | Taken::SeparatedBy { .. }
                    | Taken::FaceDown(_) => None,
                },
                size: if let Taken::IntoHand(amount) | Taken::MayCastFreeBelow(amount) = take {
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
                ..
            } => Operands::of_players(player)
                .amount(count)
                .filter(Some(filter)),
            Effect::SearchZones {
                searcher,
                owner,
                filter,
                count,
                ..
            } => Operands {
                others: Some(owner),
                ..Operands::of_players(searcher)
                    .amount(count)
                    .filter(Some(filter))
            },
            Effect::DealDamage { to, amount } | Effect::DealDamageExcess { to, amount } => {
                to.operands().amount(amount)
            }
            Effect::PreventDamage { to, from, .. } => to.operands().filter(*from),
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
                carrying, object, ..
            } => Operands {
                amount: carrying.as_ref(),
                ..match object {
                    Some(object) => Operands::of_objects(object),
                    None => Operands::NONE,
                }
            },
        }
    }
}

impl Effect {
    /// Whether it reads what a cost of its spell or ability took ([`Objects::Paid`]), which
    /// the engine does not keep: a card table refuses the definition.
    pub const fn names_paid(&self) -> bool {
        if self.operands().names_paid() {
            return true;
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                let mut i = 0;
                while i < effects.len() {
                    if effects[i].names_paid() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Branches::If {
                condition,
                then,
                otherwise,
            } => {
                condition.names_paid()
                    || then.names_paid()
                    || match otherwise {
                        Some(otherwise) => otherwise.names_paid(),
                        None => false,
                    }
            }
            Branches::Repeat {
                body,
                condition,
                action,
                times,
            } => {
                body.names_paid()
                    || match times {
                        Some(times) => times.names_paid(),
                        None => false,
                    }
                    || match condition {
                        Some(condition) => condition.names_paid(),
                        None => false,
                    }
                    || match action {
                        Some(action) => action.names_paid(),
                        None => false,
                    }
            }
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.names_paid(),
            Branches::Table(rows) => {
                let mut row = 0;
                while row < rows.len() {
                    if Effect::Sequence(rows[row].effect).names_paid() {
                        return true;
                    }
                    row += 1;
                }
                false
            }
            Branches::Single => {
                if let Effect::Reflexive {
                    condition: Some(condition),
                    ..
                } = self
                {
                    condition.names_paid()
                } else {
                    false
                }
            }
        }
    }
}
