//! Read an instruction and visit the instructions it can run.

use crate::{CounterEffect, DamageInstruction, TurnEffect};
mod branches;
mod modifications;
mod needs;

pub(crate) use branches::Branches;

use super::Effect;
use crate::continuous::RuleChange;

impl Effect {
    /// How it reaches other instructions, if it contains any.
    #[inline]
    pub(crate) const fn branches(&self) -> Branches<'_> {
        match self {
            Effect::Throw(throw) => Branches::Sequence(throw.hit),
            // Each option may be carried out, one after another.
            Effect::Sequence(effects)
            | Effect::Choice(
                super::ChoiceEffect::CollectOptions { effects, .. }
                | super::ChoiceEffect::Joint(super::JointChoice::DistinctPlayers(effects)),
            ) => Branches::Sequence(effects),
            Effect::Choice(
                super::ChoiceEffect::RollGroup(super::GroupRoll { then, .. })
                | super::ChoiceEffect::PlaceSticker { then, .. }
                | super::ChoiceEffect::ChooseLetter(then),
            ) => Branches::Sequence(then),
            Effect::Choice(super::ChoiceEffect::ResultTable(results)) => {
                Branches::Table(&[], results)
            }
            Effect::Choice(super::ChoiceEffect::ClaimPrize(prize)) => Branches::Within(prize),
            Effect::OneOf(effects)
            | Effect::Choice(super::ChoiceEffect::OneOfBy { effects, .. }) => {
                Branches::OneOf(effects)
            }
            Effect::If {
                condition,
                then,
                otherwise,
            } => Branches::If {
                condition,
                then,
                otherwise: *otherwise,
            },
            Effect::May { effect, .. } => Branches::May(effect),
            Effect::Unless { effect, cost, .. }
            | Effect::UnlessAny { effect, cost, .. }
            | Effect::EachMayPay {
                then_unpaid: effect,
                cost,
                ..
            } => Branches::Unless(effect, cost),
            // Its instructions name the player whose draw they replace as "that player", and those
            // for each vote its voter.
            Effect::ForEachPlayer { effect, .. }
            | Effect::ForLinkedPlayer(effect)
            | Effect::Choice(super::ChoiceEffect::ForEachVote { then: effect, .. })
            | Effect::ReplaceNextDraw {
                instead: effect, ..
            } => Branches::ForEachPlayer(effect),
            // The action is a player's own; the reward is carried out for the controller.
            Effect::Choice(super::ChoiceEffect::Joint(super::JointChoice::OfferEach {
                action,
                per_acceptance,
                ..
            })) => Branches::FirstWilling(action, per_acceptance),
            Effect::OwnersPut(effect)
            | Effect::ForEachTarget { effect, .. }
            | Effect::Choice(
                super::ChoiceEffect::ExilePiles { then: effect, .. }
                | super::ChoiceEffect::WithOpponent { then: effect, .. }
                | super::ChoiceEffect::UnlessSacrifices {
                    otherwise: effect, ..
                }
                | super::ChoiceEffect::ControllersMayHaveYouDraw {
                    otherwise: effect, ..
                },
            ) => Branches::Within(effect),
            Effect::FirstWilling(_, accept, decline)
            | Effect::FirstToPay {
                paid: accept,
                unpaid: decline,
                ..
            } => Branches::FirstWilling(accept, decline),
            Effect::ForEachObject { effect, .. } => Branches::ForEachObject(effect),
            Effect::Repeat { body, stop, .. } => Branches::Repeat {
                body,
                condition: stop.condition(),
                action: stop.action(),
                times: stop.times(),
            },
            Effect::ExileUntil { when_found, .. } => Branches::Within(when_found),
            Effect::Bring(super::Bring::ExileUntilCastOne { cast, .. }) => Branches::Within(cast),
            Effect::ForEachColor(body)
            | Effect::WithSavedCount(_, body)
            | Effect::Choice(
                super::ChoiceEffect::Vote { then: body, .. }
                | super::ChoiceEffect::SecretVote { then: body, .. }
                | super::ChoiceEffect::VoteForCards { then: body, .. }
                | super::ChoiceEffect::SecretVoteForPlayers { then: body }
                | super::ChoiceEffect::SecretVoteForCreatures { then: body, .. }
                | super::ChoiceEffect::JoinMana { then: body }
                | super::ChoiceEffect::ModifyInChosenOrder { then: body, .. },
            ) => Branches::Within(body),
            Effect::Discover {
                then: Some(then), ..
            } => Branches::Within(then),
            Effect::Keyword(crate::KeywordEffect::CumulativeUpkeepAction(upkeep)) => {
                Branches::Within(upkeep.each)
            }
            Effect::Keyword(crate::KeywordEffect::NextTime(crate::NextTime::LoseGame {
                instead,
            })) => Branches::Within(instead),
            Effect::RollDie(crate::Roll {
                zero_or_less,
                results,
                ..
            }) => Branches::Table(zero_or_less, results),
            Effect::Choice(super::ChoiceEffect::FlipCoinsRange(flips)) => {
                Branches::Flips(flips.outcomes())
            }
            Effect::Choice(super::ChoiceEffect::FlipPair {
                both_heads,
                both_tails,
            }) => Branches::Flips([both_heads, both_tails, &Effect::NOTHING]),
            Effect::Choice(super::ChoiceEffect::FlipForOpponents { won, lost }) => {
                Branches::Flips([won, lost, &Effect::NOTHING])
            }
            // Both are done, each reading one of two results.
            Effect::Choice(super::ChoiceEffect::AssignPair { first, other }) => {
                Branches::Flips([first, other, &Effect::NOTHING])
            }
            Effect::Choice(super::ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
                Branches::Flips(*rewards)
            }
            Effect::Choice(choice) if let Some(outcomes) = choice.after_reveal() => {
                Branches::Flips(outcomes)
            }
            Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::Keep(_)
            | Effect::SacrificeChosen { .. }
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
            | Effect::Fateseal { .. }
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
            | Effect::Manifest(_)
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::Discover { then: None, .. }
            | Effect::Keyword(_)
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::Subgame
            | Effect::FlipCoin(_)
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
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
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
            | Effect::Turn(
                TurnEffect::WinGame(_)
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
                | TurnEffect::ReverseTurnOrder
                | TurnEffect::ExtraTurn(..),
            )
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::RollAgain => Branches::Single,
        }
    }

    /// Whether any branch can suspend resolution to play a subgame.
    pub(crate) const fn starts_subgame(&self) -> bool {
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                let mut index = 0;
                while index < effects.len() {
                    if effects[index].starts_subgame() {
                        return true;
                    }
                    index += 1;
                }
                false
            }
            Branches::If {
                then, otherwise, ..
            } => {
                then.starts_subgame()
                    || match otherwise {
                        Some(effect) => effect.starts_subgame(),
                        None => false,
                    }
            }
            Branches::FirstWilling(accept, decline) => {
                accept.starts_subgame() || decline.starts_subgame()
            }
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.starts_subgame(),
            Branches::Repeat { body, action, .. } => {
                body.starts_subgame()
                    || match action {
                        Some(action) => action.starts_subgame(),
                        None => false,
                    }
            }
            Branches::Table(zero_or_less, rows) => {
                if Effect::Sequence(zero_or_less).starts_subgame() {
                    return true;
                }
                let mut row = 0;
                while row < rows.len() {
                    if Effect::Sequence(rows[row].effect).starts_subgame() {
                        return true;
                    }
                    row += 1;
                }
                false
            }
            Branches::Flips([won, lost, all]) => {
                won.starts_subgame() || lost.starts_subgame() || all.starts_subgame()
            }
            Branches::Single => matches!(self, Effect::Subgame),
        }
    }

    /// Whether `test` holds of this instruction or of one inside it that a resolution comes to.
    pub fn any(&self, test: &impl Fn(&Effect) -> bool) -> bool {
        self.any_instruction(&mut |instruction| test(instruction))
    }

    pub(crate) fn try_for_each_started_rule<E>(
        &self,
        mut visit: impl FnMut(&'static RuleChange) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut result = Ok(());
        self.any_instruction(&mut |instruction| {
            if let Some(rule) = instruction.started_rule() {
                result = visit(rule);
            }
            for rule in instruction.shared_rules() {
                if result.is_ok() {
                    result = visit(rule);
                }
            }
            result.is_err()
        });
        result
    }

    pub(super) fn any_instruction(&self, test: &mut impl FnMut(&Effect) -> bool) -> bool {
        if test(self) {
            return true;
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                effects.iter().any(|effect| effect.any_instruction(test))
            }
            Branches::If {
                then, otherwise, ..
            } => {
                then.any_instruction(test)
                    || otherwise.is_some_and(|otherwise| otherwise.any_instruction(test))
            }
            Branches::FirstWilling(accept, decline) => {
                accept.any_instruction(test) || decline.any_instruction(test)
            }
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.any_instruction(test),
            Branches::Repeat { body, action, .. } => {
                body.any_instruction(test)
                    || action.is_some_and(|action| action.any_instruction(test))
            }
            Branches::Table(zero_or_less, rows) => {
                zero_or_less
                    .iter()
                    .any(|effect| effect.any_instruction(test))
                    || rows
                        .iter()
                        .any(|row| row.effect.iter().any(|effect| effect.any_instruction(test)))
            }
            Branches::Flips(outcomes) => outcomes.iter().any(|effect| effect.any_instruction(test)),
            Branches::Single => false,
        }
    }

    /// The first rule change it starts ([`Effect::ChangeRule`]); see [`crate::Ability::rule`].
    pub const fn starts(&self) -> Option<&'static RuleChange> {
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                let mut i = 0;
                while i < effects.len() {
                    if let Some(rule) = effects[i].starts() {
                        return Some(rule);
                    }
                    i += 1;
                }
                None
            }
            Branches::If {
                then, otherwise, ..
            } => match (then.starts(), otherwise) {
                (Some(rule), _) => Some(rule),
                (None, Some(otherwise)) => otherwise.starts(),
                (None, None) => None,
            },
            Branches::FirstWilling(accept, decline) => match accept.starts() {
                Some(rule) => Some(rule),
                None => decline.starts(),
            },
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.starts(),
            Branches::Repeat { body, action, .. } => match body.starts() {
                Some(rule) => Some(rule),
                None => match action {
                    Some(action) => action.starts(),
                    None => None,
                },
            },
            Branches::Table(zero_or_less, rows) => {
                if let Some(rule) = Effect::Sequence(zero_or_less).starts() {
                    return Some(rule);
                }
                let mut row = 0;
                while row < rows.len() {
                    if let Some(rule) = Effect::Sequence(rows[row].effect).starts() {
                        return Some(rule);
                    }
                    row += 1;
                }
                None
            }
            Branches::Flips([won, lost, all]) => match (won.starts(), lost.starts()) {
                (Some(rule), _) | (None, Some(rule)) => Some(rule),
                (None, None) => all.starts(),
            },
            Branches::Single => self.started_rule(),
        }
    }

    /// The rule changes this starts beside [`Effect::started_rule`]'s, as "detain" does.
    pub const fn shared_rules(&self) -> &'static [RuleChange] {
        if let Effect::Keyword(effect) = self {
            effect.shared_rules()
        } else if let Some((_, terms)) = self.permitted_terms()
            && let Some(rule) = terms.of_its_spell()
        {
            std::slice::from_ref(rule)
        } else {
            &[]
        }
    }

    /// The rule change this instruction itself starts.
    pub(crate) const fn started_rule(&self) -> Option<&'static RuleChange> {
        match self {
            Effect::ChangeRule { rule, .. } => Some(rule),
            Effect::Turn(TurnEffect::AdditionalPhases { only, .. }) => *only,
            Effect::Goad(_) => Some(&crate::GOADED),
            Effect::Keyword(effect) => effect.started_rule(),
            Effect::MayCast { terms, .. } | Effect::MayCastUpTo { terms, .. } => {
                terms.held_for_offer()
            }
            Effect::Sequence(_)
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
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::ExtraTurn(..),
            )
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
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
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::Keep(_)
            | Effect::SacrificeChosen { .. }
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
            | Effect::DiscardCards(_)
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
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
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
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ReplaceNextDraw { .. }
            | Effect::ChangeMana { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::GrantCardAbility(_)
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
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
