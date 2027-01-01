//! The entry checks of the instructions that [`Scope::instruction`] hands on: its later arms.

use super::{
    Amount, Checked, Effect, Filter, Malformed, ManaGain, Objects, PickLimit, Players, Scope,
    Shape, Zone, die_table, one_keyword_each,
};
use crate::{CounterEffect, DamageInstruction, TurnEffect};

impl Scope<'_> {
    /// The check of an instruction's entry alone, for those no earlier arm of
    /// [`Scope::instruction`] takes.
    pub(super) const fn later_instruction(self, effect: &Effect) -> Checked {
        match effect {
            Effect::LoseLifeUnlessEach { cost, life, .. } => self.cost_each_time(cost, *life),
            Effect::EachMayPay { cost, .. } => self.offered_to_each(cost),
            Effect::MayCast {
                copy: true,
                any_number: true,
                face,
                free_below,
                ..
            } if !matches!(face, crate::CastFace::Up) || free_below.is_some() => {
                Err(Malformed::NotYet("copies of cards cast within a limit"))
            }
            // Its cost is the ability's, paid for each age counter: mana alone, life alone, both
            // together, permanents sacrificed or cards discarded.
            Effect::CumulativeUpkeep => {
                let cost = self.ability.cost();
                match cost.parts() {
                    [] => Ok(()),
                    [
                        crate::CostPart::Chosen(
                            crate::CostAction::Sacrifice,
                            crate::Chosen {
                                zone: Zone::Battlefield,
                                measure: crate::Measure::Count(1..),
                                ..
                            },
                        )
                        | crate::CostPart::Chosen(
                            crate::CostAction::Discard,
                            crate::Chosen {
                                zone: Zone::Hand,
                                other: false,
                                measure: crate::Measure::Count(1..),
                                ..
                            },
                        ),
                    ] if crate::check::no_mana(cost) => Ok(()),
                    [crate::CostPart::Life(n)] if *n > 0 => Ok(()),
                    _ => Err(Malformed::Cost),
                }
            }
            Effect::Modify {
                objects,
                modifications,
                ..
            } => self.resolved_modifications(objects, modifications),
            // Two or more keywords, one each, for the controller to choose among.
            Effect::ModifyByChoice(by) => one_keyword_each(by.choices),
            // One object, picked: a hidden pick may take up to `most`, one pick at a time.
            Effect::Choose { prompt, hidden, .. }
                if !(matches!(prompt.purpose.shape(), Shape::Pick)
                    && (prompt.most == 1 || (*hidden && prompt.most > 1))) =>
            {
                Err(Malformed::Chosen)
            }
            Effect::Choose {
                hidden: true,
                optional,
                among,
                ..
            } if !crate::check::movement::hidden_choice(*among, *optional) => {
                Err(Malformed::Chosen)
            }
            Effect::ChooseCards { prompt, .. }
                if !matches!(prompt.purpose.shape(), Shape::Pick) =>
            {
                Err(Malformed::Chosen)
            }
            // One of each kind needs the kinds.
            Effect::ChooseCards {
                among,
                limit: PickLimit::OneOfEach,
                ..
            } if !matches!(among, Objects::Matching(_, Filter::AnyOf(_))) => Err(Malformed::Chosen),
            Effect::ChooseCards { limit, .. } if limit.many_valued() => Err(Malformed::Chosen),
            Effect::ChooseCards {
                among,
                count,
                limit: PickLimit::OneOfEachInOrder | PickLimit::MostOfEach,
                ..
            } if !matches!((among, count), (Objects::Matching(_, Filter::AnyOf(kinds)), Amount::Fixed(n))
                if *n as usize == kinds.len()) =>
            {
                Err(Malformed::Chosen)
            }
            Effect::MayCast {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::MayCastUpTo {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            } => Err(Malformed::CastPlayer),
            // Only the options of a cast face up are priced with it.
            Effect::MayCast {
                terms: crate::CastTerms {
                    instead: Some(_), ..
                },
                face,
                ..
            } if !matches!(face, crate::CastFace::Up) => Err(Malformed::NotYet(
                "CastTerms::instead of a cast that is not face up",
            )),
            _ if crate::check::casting::limits_cards_by_mana_value(effect) => {
                Err(Malformed::CastLimitOnCard)
            }
            _ if crate::check::casting::substitute_conflicts(effect) => Err(Malformed::NotYet(
                "MayCast::instead beside free, a limit or another face",
            )),
            Effect::ExileUntil {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::RevealUntil {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::RevealUntilCounted {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::Discover {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            } => Err(Malformed::ExilePlayer),
            Effect::ExileUntil {
                matching: crate::ExileMatch::SharesTypeWithTriggeringSpell,
                ..
            } if !matches!(self.ability.trigger(), Some(trigger) if trigger.event.is_cast()) => {
                Err(Malformed::TriggeredOn)
            }
            Effect::MayCast {
                terms, free_below, ..
            } => self.offered(terms, free_below.is_some()),
            Effect::MayCastUpTo { terms, .. } => crate::check::costs::offered_up_to_terms(terms),
            Effect::PermitCast { terms, .. } => self.permitted(terms),
            Effect::PermitCastFreeFor { terms, .. } => self.permitted_free_for(terms),
            // What a permanent enters changed to is settled as it arrives, so it reads nothing.
            Effect::PutOntoBattlefield(crate::PutOnto { changed, .. })
                if !crate::check::movement::enters_changed(changed) =>
            {
                Err(Malformed::NotYet(
                    "PutOnto::changed with other than added or set card types or colors, a subtype, a name, keywords, a granted ability, a fixed base power and toughness, a removed subtype or losing one or all abilities",
                ))
            }
            Effect::PutOntoBattlefield(crate::PutOnto { changed, .. })
            | Effect::PutOntoAttached {
                put: crate::PutOnto { changed, .. },
                ..
            } if !crate::check::movement::grants_listed(changed, self.face.grants.len()) => {
                Err(Malformed::Grant)
            }
            // "An opponent's control" is `EachOpponent`, one of whom the controller chooses.
            Effect::PutOntoBattlefield(crate::PutOnto {
                under: Some(Players::EachPlayer | Players::EachOther(_)),
                ..
            })
            | Effect::ReturnTransformed {
                under: Some(Players::EachPlayer | Players::EachOpponent | Players::EachOther(_)),
                ..
            }
            | Effect::ReturnTransformedAttached(crate::TransformedAttached {
                under: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }) => Err(Malformed::Under),
            Effect::ReturnTransformedAttached(attached) if !attached.names_one_host() => Err(
                Malformed::NotYet("a card returned attached to one of several hosts"),
            ),
            Effect::PutOntoAttached { put, .. }
                if crate::check::attach::attaches_each(put, self.ability) =>
            {
                self.instruction(&Effect::PutOntoBattlefield(put))
            }
            Effect::PutOntoAttached { .. } => Err(Malformed::PutOntoAttached),
            Effect::Bring(crate::Bring::PutBlocking { put, .. }) => {
                if put.attacking.is_some() || put.attacking_if.is_some() {
                    return Err(Malformed::NotYet(
                        "a card put onto the battlefield both attacking and blocking",
                    ));
                }
                self.instruction(&Effect::PutOntoBattlefield(put))
            }
            Effect::Dig { .. } => crate::check::movement::dig(effect),
            Effect::Damage(
                DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageExcess { .. }
                | DamageInstruction::DealDamageUnpreventable { .. }
                | DamageInstruction::DealDamageUnstoppable { .. },
            ) => crate::check::prevention::damage(effect),
            Effect::Delay { .. } => self.delay(effect),
            Effect::GrantTrigger { ability, player } => {
                crate::check::trigger::granted(self.face, *ability, player.is_some())
            }
            Effect::Choice(crate::ChoiceEffect::Joint(
                crate::JointChoice::TapOneForEach { then, .. }
                | crate::JointChoice::DrawThenOffer { then, .. },
            )) if !crate::check::is_reflexive(self.face.abilities, *then) => {
                Err(Malformed::Delayed)
            }
            // A reflexive ability is one of the face's own, written with `Trigger::REFLEXIVE`.
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                ..
            } => {
                if !crate::check::is_reflexive(self.face.abilities, *ability) {
                    Err(Malformed::Delayed)
                } else if let Some(condition) = condition
                    && let Err(malformed) = self.condition(condition)
                {
                    Err(malformed)
                } else if let Some(carrying) = carrying {
                    self.amount(carrying)
                } else {
                    Ok(())
                }
            }
            Effect::Mana(
                ManaGain::InAnyCombination { colors, .. }
                | ManaGain::KeptInColors(crate::KeptManaInColors { colors, .. }),
            ) if !colors.is_multicolored() => Err(Malformed::ManaCombination),
            Effect::RegenerateThen(crate::RegenerateThen { then, .. }) => {
                crate::check::regeneration::rider(self.face.abilities, *then)
            }
            Effect::Turn(TurnEffect::ExtraTurn(_, Some(ability))) => self.in_extra_turn(*ability),
            Effect::GetEmblem { emblem, .. } => crate::check::check_emblem(emblem),
            Effect::RollDie(roll) => die_table(roll),
            Effect::MayPay { cost, .. } => self.offered_cost(cost),
            Effect::FirstToPay { cost, paid, .. } => {
                let life = matches!(cost.parts(), [crate::CostPart::Life(_)])
                    && matches!(**paid, Effect::PutIntoGraveyard(_));
                let its_cost = matches!(
                    (cost.parts(), **paid),
                    ([crate::CostPart::ItsManaCost], Effect::Counter(_))
                );
                if (life || its_cost) && cost.mana.is_same_as(&crate::ManaCost::generic(0)) {
                    Ok(())
                } else {
                    Err(Malformed::Choose)
                }
            }
            Effect::MayPayAnyTimes { cost, .. } => crate::check::costs::any_times_cost(cost),
            Effect::MayPayBoundedX { cost, .. } => crate::check::costs::bounded_x_cost(cost),
            Effect::MayPayUpTo { cost, most, .. } => crate::check::costs::up_to_cost(cost, *most),
            Effect::ChangeMana {
                change:
                    crate::ManaChange::Adds {
                        added: crate::Added::AnyColor(0),
                        ..
                    },
                ..
            } => Err(Malformed::ManaChange),
            Effect::ChangeMana { change, .. } if !change.fits_an_effect() => {
                Err(Malformed::ManaChange)
            }
            Effect::ChooseValue {
                kind: crate::continuous::ChosenKind::Number { min, max },
                ..
            } if *min > *max => Err(Malformed::Chosen),
            Effect::ChooseValue {
                kind,
                among: Some(filter),
                ..
            } if !crate::check::choices::narrows(*kind, **filter) => Err(Malformed::ChosenAmong),
            Effect::Choice(crate::ChoiceEffect::NoteUnnotedCreatureType) => {
                crate::check::trigger::notes_creature_type(self.ability)
            }
            Effect::Choice(crate::ChoiceEffect::NoteUnnotedTypeOf(objects)) => {
                crate::check::trigger::notes_type_of(self.ability, objects)
            }
            Effect::Choice(choice @ crate::ChoiceEffect::ChooseUnchosenCardCopy(_)) => {
                crate::check::choices::copies_unchosen(self.ability, choice)
            }
            Effect::Choice(crate::ChoiceEffect::ForEachVote { option, .. })
                if *option as usize >= self.vote_options =>
            {
                Err(Malformed::NotYet(
                    "ChoiceEffect::ForEachVote of no option of a vote that the instruction is part of",
                ))
            }
            Effect::Choice(choice) => crate::check::choices::choice(choice),
            Effect::Sequence(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::If { .. }
            | Effect::FirstWilling(..)
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForLinkedPlayer(_)
            | Effect::OwnersPut(_)
            | Effect::ReplaceNextDraw { .. }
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
            | Effect::LookAt { .. }
            | Effect::ChooseValue { .. }
            | Effect::Counter(_)
            | Effect::CopySpell { .. }
            | Effect::Destroy { .. }
            | Effect::Regenerate(_)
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
            | Effect::Exile(_)
            | Effect::Airbend(_)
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
            | Effect::ExileUntil { .. }
            | Effect::Wish { .. }
            | Effect::Bring(_)
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::Draw { .. }
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DrawUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::Fateseal { .. }
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::Discover { .. }
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::Throw(_)
            | Effect::DealDamage { .. }
            | Effect::Damage(
                DamageInstruction::DealDamageToEach { .. }
                | DamageInstruction::PreventDamage { .. }
                | DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. }
                | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach { .. },
            )
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateTokensOfEach { .. }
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
                | CounterEffect::AddCountersBy { .. }
                | CounterEffect::AddCountersUpTo { .. }
                | CounterEffect::EntersWithAdditional { .. }
                | CounterEffect::AddCounterKinds { .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind { .. }
                | CounterEffect::PutTriggeredCounters { .. },
            )
            | Effect::Earthbend { .. }
            | Effect::Assimilate(_)
            | Effect::AddPlayerCounters { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::Mana(_)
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
            | Effect::AttachToPlayer { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::ChangeMana { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::UntapUpTo { .. }
            | Effect::Turn(
                TurnEffect::WinGame(_)
                | TurnEffect::DrawGame
                | TurnEffect::LoseGame(_)
                | TurnEffect::ControlPlayer(..)
                | TurnEffect::ControlPlayerBy { .. }
                | TurnEffect::RestartGame { .. }
                | TurnEffect::EndTurn
                | TurnEffect::AdditionalStep(_)
                | TurnEffect::AdditionalPhases { .. }
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::ReverseTurnOrder
                | TurnEffect::ExtraTurn(_, None)
                | TurnEffect::AdditionalStepPhases { .. },
            )
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::RollAgain
            | Effect::ChangeRule { .. }
            | Effect::CounterInto { .. }
            | Effect::CreateSizedTokens { .. }
            | Effect::GrantCardAbility { .. }
            | Effect::Keyword { .. }
            | Effect::Manifest { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::OnStack(
                crate::StackEffect::CounterOpponentsUnlessPaid(_)
                | crate::StackEffect::CounterOpposingEntries
                | crate::StackEffect::CounterAbilities(_)
                | crate::StackEffect::CopyControlledExceptSelf
                | crate::StackEffect::RetargetAnyOthers
                | crate::StackEffect::ExileOtherSpellsAndCounterAbilities
                | crate::StackEffect::PutRemembered { .. }
                | crate::StackEffect::ChangeTargets { .. }
                | crate::StackEffect::CopyForEachLegal { .. }
                | crate::StackEffect::CopyForEachPermanentOrPlayer { .. }
                | crate::StackEffect::CopyForOtherOpponents
                | crate::StackEffect::CopyForPaidTargets { .. }
                | crate::StackEffect::CopyTargeting { .. }
                | crate::StackEffect::CounterOntoBattlefield { .. }
                | crate::StackEffect::CounterThenMayCopy { .. }
                | crate::StackEffect::CounterToLibraryBottom { .. }
                | crate::StackEffect::CounterToLibraryEnd { .. }
                | crate::StackEffect::DoubleX { .. }
                | crate::StackEffect::ExileAndReturnAtEndStep { .. }
                | crate::StackEffect::ExileOnResolveWith { .. }
                | crate::StackEffect::ExileRemembered { .. }
                | crate::StackEffect::GainControl { .. }
                | crate::StackEffect::GainsRebound { .. }
                | crate::StackEffect::MayExileLinkedAsResolves { .. }
                | crate::StackEffect::PlotAsResolves { .. }
                | crate::StackEffect::RetargetByGreatestReveal { .. }
                | crate::StackEffect::SetX { .. }
                | crate::StackEffect::SuspendAsResolves { .. }
                | crate::StackEffect::Ward,
            ) => Ok(()),
        }
    }
}
