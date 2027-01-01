//! [`Effect::asks`]: whether carrying out an effect may ask a player to choose.

use super::{Effect, LibraryPosition, Objects};
use crate::ManaGain;
use crate::continuous::{Governed, Modification, Protection};
use crate::filter::Filter;
use crate::{Cost, CostAction, CostPart, KeywordEffect, PlayersEffect};
use crate::{CounterEffect, DamageInstruction, TurnEffect};

impl Effect {
    /// Whether the controller of [`Objects::Each`] faces a villainous choice about it: "For each of
    /// them, that creature's controller faces a villainous choice". An [`Effect::ForEachObject`]
    /// is then done for the objects of one player after another's, and the ability's controller
    /// chooses the order of each player's.
    pub const fn is_faced_by_each_controller(&self) -> bool {
        matches!(
            self,
            Effect::Choice(super::ChoiceEffect::OneOfBy {
                player: crate::Players::ControllerOf(Objects::Each),
                villainous: true,
                ..
            })
        )
    }

    /// Whether the controller of [`Objects::Each`] carries this out: "for each permanent exiled
    /// this way, its controller reveals cards from the top of their library until ...". An
    /// [`Effect::ForEachObject`] is then done once for each permanent, and each player chooses
    /// the order of theirs.
    pub const fn is_by_each_controller(&self) -> bool {
        matches!(
            self,
            Effect::RevealUntil {
                player: crate::Players::ControllerOf(Objects::Each),
                ..
            }
        )
    }

    /// Whether carrying this out for one object and then another comes to the same in either
    /// order, so an [`Effect::ForEachTarget`] of it asks for none: counters put on one permanent
    /// change nothing about those put on the next, and the delayed triggers set up beside them
    /// are ordered as they trigger.
    pub const fn is_alike_in_any_order(&self) -> bool {
        let &Effect::Sequence(mut steps) = self else {
            return matches!(self, Effect::AddCounters { .. } | Effect::Delay { .. });
        };
        while let [step, rest @ ..] = steps {
            if !step.is_alike_in_any_order() {
                return false;
            }
            steps = rest;
        }
        true
    }

    /// Whether carrying this out may ask a player to choose
    /// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of a
    /// spell or ability offers any choices other than choices already made as part of
    /// casting the spell, activating the ability, or otherwise putting the spell or ability
    /// on the stack, the player announces these while applying the effect." The kind of mana
    /// a mana ability adds is chosen as it is activated, so [`crate::ManaGain::Choice`] asks nothing.
    pub const fn asks(&self) -> bool {
        match *self {
            Effect::Keyword(keyword) => keyword.asks(),
            // What replaces the draw is carried out as this ability's own instructions, as
            // Words of Wind has each player return a permanent in place of a draw.
            Effect::ReplaceNextDraw { instead, .. } => instead.asks(),
            Effect::Bring(
                super::Bring::ExileUntilLeaves { .. }
                | super::Bring::ExileNoting(_)
                | super::Bring::IntoCommandZone(_),
            ) => false,
            // "You gain protection from the color of your choice".
            Effect::ChangeRule { rule, .. } => matches!(
                rule.what,
                Governed::PlayerProtection(Protection::ChosenColor)
            ),
            Effect::Bring(
                super::Bring::ReturnCountedByType { put, .. }
                | super::Bring::ReturnCountedByFilter { put, .. }
                | super::Bring::ReturnNoted(put)
                | super::Bring::PutBlocking { put, .. },
            ) => Effect::PutOntoBattlefield(put).asks(),
            // Whether to cast the card found is asked, what one that enters attacking attacks, and
            // the order of a rest that goes to the
            // bottom "in any order".
            Effect::RevealUntil {
                then:
                    Some(
                        &crate::Revealed {
                            found:
                                crate::PutTo::CastFreeOrBottom
                                | crate::PutTo::BattlefieldAttacking
                                | crate::PutTo::BattlefieldOrHand { .. },
                            ..
                        }
                        | &crate::Revealed {
                            rest: crate::LibraryRest::Bottom(crate::LibraryOrder::Any),
                            ..
                        },
                    ),
                ..
            }
            | Effect::RevealUntilCounted {
                then:
                    &crate::Revealed {
                        found:
                            crate::PutTo::CastFreeOrBottom
                            | crate::PutTo::BattlefieldAttacking
                            | crate::PutTo::BattlefieldOrHand { .. },
                        ..
                    }
                    | &crate::Revealed {
                        rest: crate::LibraryRest::Bottom(crate::LibraryOrder::Any),
                        ..
                    },
                ..
            }
            | Effect::FirstWilling(..)
            | Effect::FirstToPay { .. }
            | Effect::Counters(
                CounterEffect::RemoveCounters { kind: None, .. }
                | CounterEffect::RemoveCounters { up_to: true, .. }
                | CounterEffect::MoveCounter { kind: None, .. }
                | CounterEffect::MoveSomeCounters { .. }
                | CounterEffect::RemovePlayerCounters { kind: None, .. }
                | CounterEffect::RemovePlayerCounters { up_to: true, .. }
                | CounterEffect::AddCountersUpTo { .. }
                | CounterEffect::AddCounterOfChoice { .. }
                | CounterEffect::DistributeCounters { .. }
                | CounterEffect::DistributeCountersBy { .. },
            )
            | Effect::CreateTokens {
                arrival:
                    super::Arrival {
                        attacking: Some(super::Attacking::Players(_)),
                        ..
                    },
                ..
            }
            | Effect::CreateCopies {
                arrival:
                    super::Arrival {
                        attacking: Some(super::Attacking::Players(_)),
                        ..
                    },
                ..
            }
            | Effect::PutOntoBattlefield(&super::PutOnto {
                attacking: Some(super::Attacking::Players(_)),
                ..
            })
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::OneOf(_)
            | Effect::Doors { .. }
            | Effect::Throw(_)
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
            | Effect::Discard { .. }
            | Effect::DiscardUpTo { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::DrawUpTo { .. }
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::Discover { .. }
            | Effect::Mutate(_)
            | Effect::UntapUpTo { .. }
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::Attach {
                objects: Objects::This,
                to: Objects::Those,
            }
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(_)
            | Effect::AttachToPlayer { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::Keep(_)
            | Effect::Damage(DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. })
            | Effect::SacrificeChosen { .. }
            | Effect::ChooseValue { .. }
            | Effect::Choice(_)
            | Effect::Mana(
                ManaGain::InAnyCombination { .. }
                | ManaGain::RestrictedCombination { .. }
                | ManaGain::KeptRestrictedCombination { .. }
                | ManaGain::InAnyCombinationOf(_)
                | ManaGain::KeptInColors(_)
                | ManaGain::OfOneColor { .. }
                | ManaGain::TwoColors(_),
            )
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::ModifyByChoice(_)
            | Effect::ChangeText { .. }
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ExchangeZones(_)
            | Effect::Dig { .. }
            | Effect::MeldAttacking(_)
            | Effect::Fateseal { .. }
            | Effect::Wish { .. }
            | Effect::Bring(_)
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::Turn(TurnEffect::RestartGame { .. } | TurnEffect::EndTurn)
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::Proliferate
            | Effect::PutIntoLibrary {
                position:
                    LibraryPosition::TopOrBottom
                    | LibraryPosition::FromTopOrBottom(_)
                    | LibraryPosition::TopAnyOrder
                    | LibraryPosition::TopOwnerOrder
                    | LibraryPosition::TopAnyOrderByController
                    | LibraryPosition::BottomAnyOrder,
                ..
            } => true,
            Effect::Sequence(effects) => {
                let mut i = 0;
                while i < effects.len() {
                    if effects[i].asks() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Effect::If {
                then, otherwise, ..
            } => {
                then.asks()
                    || match otherwise {
                        Some(otherwise) => otherwise.asks(),
                        None => false,
                    }
            }
            Effect::ForEachPlayer { effect, .. }
            | Effect::ForLinkedPlayer(effect)
            | Effect::OwnersPut(effect)
            | Effect::ForEachColor(effect)
            | Effect::WithSavedCount(_, effect) => effect.asks(),
            // The controller chooses which of one player's targets is next.
            Effect::ForEachTarget { effect, .. } => {
                !effect.is_alike_in_any_order() || effect.asks()
            }
            // A player who controlled several of the objects chooses which is next.
            Effect::ForEachObject { effect, .. } => effect.is_by_each_controller() || effect.asks(),
            // "You may repeat this process" asks before each further pass.
            Effect::Repeat { body, stop, .. } => {
                matches!(stop, super::Stop::PlayerChooses)
                    || body.asks()
                    || match stop.action() {
                        Some(action) => action.asks(),
                        None => false,
                    }
            }
            Effect::ExileUntil { when_found, .. } => when_found.asks(),
            // The roll itself asks nothing: chance decides it (see CR 706.1a).
            Effect::RollDie(crate::Roll {
                zero_or_less,
                results,
                ..
            }) => {
                if Effect::Sequence(zero_or_less).asks() {
                    return true;
                }
                let mut row = 0;
                while row < results.len() {
                    if Effect::Sequence(results[row].effect).asks() {
                        return true;
                    }
                    row += 1;
                }
                false
            }
            // The copies' new targets are chosen as they are made (CR 707.10c).
            Effect::CopySpell { new_targets, .. } => new_targets,
            // A source of the controller's choice is chosen as the shield begins, as is the color
            // of its sources.
            Effect::Damage(DamageInstruction::PreventDamage {
                from, prevention, ..
            }) => match from {
                Some(Filter::Chosen(_)) => true,
                // "That source", which an instruction before had them choose.
                Some(Filter::OneOf(Objects::Those)) | None => false,
                Some(_) => !prevention.covers_each_source(),
            },
            // So is the source of damage that is dealt to something else.
            Effect::ReplaceDamage { rewrite, .. } => matches!(
                rewrite,
                crate::Rewrite::RedirectNext {
                    choose_source: true,
                    ..
                } | crate::Rewrite::RedirectNextEvent {
                    choose_source: true,
                    ..
                } | crate::Rewrite::RedirectNextToController {
                    choose_source: true,
                } | crate::Rewrite::AlsoDealtToController
                    | crate::Rewrite::RedirectAllFrom { .. }
            ),
            Effect::Modify { modifications, .. } => Modification::any_asks(modifications),
            Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::LookAt { .. }
            | Effect::Counter(_)
            | Effect::CounterInto { .. }
            | Effect::Destroy { .. }
            | Effect::Regenerate(_)
            | Effect::RegenerateThen(_)
            | Effect::RemoveAllDamage(_)
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SwapTapped(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::Goad(_)
            | Effect::SetPrepared { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::DiscardCards(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::Flip(_)
            | Effect::BecomeBlocked(_)
            | Effect::TurnFaceUp(_)
            | Effect::TurnFaceDown(_)
            | Effect::Reveal(_)
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::ChooseFor(_)
            | Effect::PutIntoLibrary { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::GrantCardAbility(_)
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::Shuffle { .. }
            | Effect::ChangeSpeed { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::Draw { .. }
            | Effect::Mill { .. }
            | Effect::Manifest(_)
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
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
            | Effect::Counters(
                CounterEffect::AddRandomMissingCounter { .. }
                | CounterEffect::RemoveCounters { .. }
                | CounterEffect::RemovePlayerCounters { .. }
                | CounterEffect::RemoveAllCounters(_)
                | CounterEffect::RemoveAllCountersFrom(_)
                | CounterEffect::DoubleCounters { .. }
                | CounterEffect::DoublePlayerCounters { .. }
                | CounterEffect::MoveCounter { .. }
                | CounterEffect::MoveOneOfEachMissingCounter { .. }
                | CounterEffect::PutCountersOf { .. }
                | CounterEffect::AddCountersToBoth { .. }
                | CounterEffect::AddCounterKinds { .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                | CounterEffect::PutTriggeredCounters(_)
                | CounterEffect::AddCountersBy { .. }
                | CounterEffect::EntersWithAdditional { .. },
            )
            | Effect::AddCounters { .. }
            | Effect::Earthbend { .. }
            | Effect::Assimilate(_)
            | Effect::AddPlayerCounters { .. }
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Mana(
                ManaGain::Choice { .. }
                | ManaGain::OfKind { .. }
                | ManaGain::Kept { .. }
                | ManaGain::KeptRestricted { .. }
                | ManaGain::Product { .. },
            )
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
            | Effect::Damage(
                DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. }
                | DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach { .. }
                | DamageInstruction::DealDamageToEach { .. }
                | DamageInstruction::DealDamageExcess { .. }
                | DamageInstruction::DealDamageUnpreventable { .. }
                | DamageInstruction::DealDamageUnstoppable { .. },
            )
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::Attach { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::DealDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ChangeMana { .. }
            | Effect::Delay { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::Turn(
                TurnEffect::WinGame(_)
                | TurnEffect::DrawGame
                | TurnEffect::LoseGame(_)
                | TurnEffect::ControlPlayer(..)
                | TurnEffect::ControlPlayerBy { .. }
                | TurnEffect::AdditionalStep(_)
                | TurnEffect::AdditionalStepPhases(..)
                | TurnEffect::AdditionalPhases { .. }
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::ReverseTurnOrder
                | TurnEffect::ExtraTurn(..),
            )
            | Effect::TakeDesignation { .. }
            | Effect::RollAgain => false,
        }
    }

    /// What the hidden pick of this effect, if it has one, picks among: an
    /// [`Effect::Choose`] with `hidden`, as each player's pick of a card from their hand in
    /// turn order before the cards are put onto the battlefield together ([CR 101.4a]): "If an
    /// effect has each player choose a card in a hidden zone, such as their hand or library,
    /// those cards may remain face down as they're chosen. However, each player must clearly
    /// indicate which face-down card they are choosing." A hidden pick is optional, and is
    /// asked whether or not any candidate passes, so that the other players do not learn from
    /// being asked or not. Its candidates are the cards of a hidden zone
    /// ([`crate::Malformed::Chosen`]), and an effect has at most one.
    ///
    /// The cards put into the first of two piles ([`crate::Taken::FaceDownPile`],
    /// [`crate::Taken::RevealedPiles`]) are picked so too, among any cards of the player's own
    /// library.
    ///
    /// So are the card a player discards where the cost offered may be a sacrifice or a
    /// discard, or is paid by each player in turn, the cards a player keeps in their hand and
    /// the Aura card of an aura swap, each among cards of their own hand.
    ///
    /// [CR 101.4a]: https://yawgatog.com/resources/magic-rules/#R1014a
    pub fn hidden_pick(&self) -> Option<Objects> {
        let found = core::cell::Cell::new(None);
        self.any(&|effect| {
            if let Some((among, _, true)) = effect.choice() {
                found.set(Some(among));
                true
            } else if let Effect::Dig {
                take:
                    crate::Taken::FaceDownPile { .. }
                    | crate::Taken::ExiledFaceDownPile { .. }
                    | crate::Taken::RevealedPiles { .. }
                    | crate::Taken::OneFromRevealedPileRestBottom { .. }
                    | crate::Taken::SeparatedBy { .. }
                    | crate::Taken::SearchOneOfTwoPiles { .. }
                    | crate::Taken::OpponentSeparatesPiles,
                ..
            } = effect
            {
                found.set(Some(Objects::InZoneOf {
                    zone: crate::ids::Zone::Library,
                    players: &crate::Players::You,
                    filter: crate::Filter::Any,
                }));
                true
            } else if let Some(filter) = effect.hidden_hand_pick() {
                found.set(Some(Objects::InZoneOf {
                    zone: crate::ids::Zone::Hand,
                    players: &crate::Players::You,
                    filter,
                }));
                true
            } else {
                false
            }
        });
        found.get()
    }

    /// The filter of the card this instruction has a player pick from their hand without
    /// showing it, where it is a payment or a keyword that does so.
    fn hidden_hand_pick(&self) -> Option<Filter> {
        // A plain "unless they discard a card" is no hidden pick: only a choice of costs is.
        if let Effect::Unless { cost, .. } | Effect::UnlessAny { cost, .. } = *self
            && let [CostPart::OneOf(ways)] = cost.parts()
        {
            discarded_by(ways)
        } else if let Effect::EachMayPay { cost, .. } | Effect::LoseLifeUnlessEach { cost, .. } =
            *self
        {
            match cost.parts() {
                [CostPart::OneOf(ways)] => discarded_by(ways),
                _ => discarded_by(core::slice::from_ref(&cost)),
            }
        } else if let Effect::Keyword(&KeywordEffect::AuraSwap) = *self {
            Some(KeywordEffect::AURA_CARD)
        } else if let Effect::Keyword(&KeywordEffect::Players(
            PlayersEffect::KeepInHandShuffleRest { .. },
        )) = *self
        {
            Some(Filter::Any)
        } else {
            None
        }
    }

    /// The candidates of a pick, whether it is optional, and whether it is hidden.
    pub(super) const fn choice(&self) -> Option<(Objects, bool, bool)> {
        match *self {
            Effect::Choose {
                among,
                optional,
                hidden,
                ..
            } => Some((among, optional, hidden)),
            // With none to choose among, the instructions after it still run, as Doomsday's
            // loss of life does.
            Effect::ChooseCards { .. }
            | Effect::Keep(_)
            | Effect::SacrificeChosen { .. }
            | Effect::Sequence(_)
            | Effect::RollDie(crate::Roll { .. })
            | Effect::RollAgain
            | Effect::Turn(
                TurnEffect::ReverseTurnOrder
                | TurnEffect::WinGame(_)
                | TurnEffect::DrawGame
                | TurnEffect::LoseGame(_)
                | TurnEffect::ControlPlayer(..)
                | TurnEffect::ControlPlayerBy { .. }
                | TurnEffect::RestartGame { .. }
                | TurnEffect::EndTurn
                | TurnEffect::AdditionalStep(_)
                | TurnEffect::AdditionalStepPhases(..)
                | TurnEffect::AdditionalPhases { .. }
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::ExtraTurn(..),
            )
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForLinkedPlayer(_)
            | Effect::OwnersPut(_)
            | Effect::FirstWilling(..)
            | Effect::FirstToPay { .. }
            | Effect::ForEachObject { .. }
            | Effect::ForEachTarget { .. }
            | Effect::ForEachColor(_)
            | Effect::WithSavedCount(..)
            | Effect::OneOf(_)
            | Effect::Repeat { .. }
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::ChooseFor(_)
            | Effect::LookAt { .. }
            | Effect::ChooseValue { .. }
            | Effect::Choice(_)
            | Effect::Counter(_)
            | Effect::CounterInto { .. }
            | Effect::CopySpell { .. }
            | Effect::Destroy { .. }
            | Effect::Regenerate(_)
            | Effect::RegenerateThen(_)
            | Effect::RemoveAllDamage(_)
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SwapTapped(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(_)
            | Effect::AttachToPlayer { .. }
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::Goad(_)
            | Effect::SetPrepared { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::DiscardCards(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
            | Effect::BecomeBlocked(_)
            | Effect::TurnFaceUp(_)
            | Effect::TurnFaceDown(_)
            | Effect::Doors { .. }
            | Effect::Reveal(_)
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ExchangeZones(_)
            | Effect::Shuffle { .. }
            | Effect::ChangeSpeed { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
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
            | Effect::DrawUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::Manifest(_)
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
            | Effect::Damage(
                DamageInstruction::DealDamageToEach { .. }
                | DamageInstruction::DealDamageExcess { .. }
                | DamageInstruction::DealDamageUnpreventable { .. }
                | DamageInstruction::DealDamageUnstoppable { .. }
                | DamageInstruction::PreventDamage { .. }
                | DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. }
                | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                | DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach { .. },
            )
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
            | Effect::Counters(
                CounterEffect::AddCounterOfChoice { .. }
                | CounterEffect::AddRandomMissingCounter { .. }
                | CounterEffect::DistributeCounters { .. }
                | CounterEffect::DistributeCountersBy { .. }
                | CounterEffect::RemoveCounters { .. }
                | CounterEffect::RemovePlayerCounters { .. }
                | CounterEffect::RemoveAllCounters(_)
                | CounterEffect::RemoveAllCountersFrom(_)
                | CounterEffect::DoubleCounters { .. }
                | CounterEffect::DoublePlayerCounters { .. }
                | CounterEffect::MoveCounter { .. }
                | CounterEffect::MoveOneOfEachMissingCounter { .. }
                | CounterEffect::MoveSomeCounters { .. }
                | CounterEffect::PutCountersOf { .. }
                | CounterEffect::AddCountersToBoth { .. }
                | CounterEffect::AddCounterKinds { .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                | CounterEffect::PutTriggeredCounters(_)
                | CounterEffect::AddCountersBy { .. }
                | CounterEffect::AddCountersUpTo { .. }
                | CounterEffect::EntersWithAdditional { .. },
            )
            | Effect::Earthbend { .. }
            | Effect::Assimilate(_)
            | Effect::AddPlayerCounters { .. }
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
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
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
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_) => None,
        }
    }
}

/// The filter of the cards that one of `ways` discards, if any does. Any card where several do,
/// as one pick does not say which of them it was made for.
fn discarded_by(ways: &[Cost]) -> Option<Filter> {
    let mut discards = ways.iter().filter_map(|way| match way.parts() {
        [CostPart::Chosen(CostAction::Discard, chosen)] => Some(chosen.filter),
        _ => None,
    });
    let first = discards.next()?;
    Some(if discards.next().is_some() {
        Filter::Any
    } else {
        first
    })
}
