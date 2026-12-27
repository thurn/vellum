//! Read an instruction and visit the instructions it can run.

mod branches;
mod needs;

pub(crate) use branches::Branches;

use super::Effect;
use crate::continuous::{Modification, RuleChange};

impl Effect {
    /// How it reaches other instructions, if it contains any.
    #[inline]
    #[allow(
        clippy::too_many_lines,
        reason = "every effect is classified explicitly"
    )]
    pub(crate) const fn branches(&self) -> Branches<'_> {
        match self {
            Effect::Sequence(effects) => Branches::Sequence(effects),
            Effect::Throw(throw) => Branches::Sequence(throw.hit),
            Effect::OneOf(effects) => Branches::OneOf(effects),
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
            // Its instructions name the player whose draw they replace as "that player".
            Effect::ForEachPlayer { effect, .. }
            | Effect::ReplaceNextDraw {
                instead: effect, ..
            } => Branches::ForEachPlayer(effect),
            Effect::FirstWilling(_, accept, decline) => Branches::FirstWilling(accept, decline),
            Effect::ForEachObject { effect, .. } => Branches::ForEachObject(effect),
            Effect::Repeat { body, stop, .. } => Branches::Repeat {
                body,
                condition: stop.condition(),
                action: stop.action(),
                times: stop.times(),
            },
            Effect::ExileUntil { when_found, .. } => Branches::Within(when_found),
            Effect::Bring(super::Bring::ExileUntilCastOne { cast, .. }) => Branches::Within(cast),
            Effect::ForEachColor(body) | Effect::WithSavedCount(_, body) => Branches::Within(body),
            Effect::Discover {
                then: Some(then), ..
            } => Branches::Within(then),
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
            Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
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
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves(_)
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
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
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
            | Effect::DiscardAtRandom { .. }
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
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::ExchangeControl(..)
            | Effect::DealDamageSplit { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::DealDamageToThemselves(_)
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
            | Effect::WinGame(_)
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::LoseGame(_)
            | Effect::ControlPlayer(..)
            | Effect::RestartGame { .. }
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::AdditionalPhases { .. }
            | Effect::RollAgain
            | Effect::ExtraTurn(..) => Branches::Single,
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

    /// The layer modifications this instruction starts.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line per instruction.
    pub const fn modifications(&self) -> &'static [Modification] {
        match *self {
            Effect::Modify { modifications, .. } => modifications,
            Effect::ModifyByChoice(by) => by.choices,
            Effect::Earthbend { .. } => crate::ability::EARTHBEND_BECOMES,
            Effect::Keyword(keyword) => keyword.modifications(),
            Effect::PutOntoBattlefield(onto) | Effect::PutOntoAttached { put: onto, .. } => {
                onto.changed
            }
            Effect::Sequence(_)
            | Effect::RollDie(crate::Roll { .. })
            | Effect::RollAgain
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::FirstWilling(..)
            | Effect::ForEachObject { .. }
            | Effect::ForEachColor(_)
            | Effect::WithSavedCount(..)
            | Effect::OneOf(_)
            | Effect::Repeat { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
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
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves(_)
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
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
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
            | Effect::DiscardAtRandom { .. }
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
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(_)
            | Effect::AddCounters { .. }
            | Effect::AddCounterOfChoice { .. }
            | Effect::AddRandomMissingCounter { .. }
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
            | Effect::ChangeText { .. }
            | Effect::NoteLifeTotal(_)
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::ExchangeControl(..)
            | Effect::DealDamageSplit { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::DealDamageToThemselves(_)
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
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::AdditionalPhases { .. }
            | Effect::ExtraTurn(..) => &[],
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
            && let Some(rule) = terms.lowered_by()
        {
            std::slice::from_ref(rule)
        } else {
            &[]
        }
    }

    /// The rule change this instruction itself starts.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line per instruction.
    pub(crate) const fn started_rule(&self) -> Option<&'static RuleChange> {
        match self {
            Effect::ChangeRule { rule, .. } => Some(rule),
            Effect::AdditionalPhases { only, .. } => *only,
            Effect::Goad(_) => Some(&crate::GOADED),
            Effect::Keyword(effect) => effect.started_rule(),
            Effect::MayCast { terms, .. } | Effect::MayCastUpTo { terms, .. } => terms.reduction(),
            Effect::Sequence(_)
            | Effect::RollDie(crate::Roll { .. })
            | Effect::RollAgain
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::FirstWilling(..)
            | Effect::ForEachObject { .. }
            | Effect::ForEachColor(_)
            | Effect::WithSavedCount(..)
            | Effect::OneOf(_)
            | Effect::Repeat { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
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
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves(_)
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
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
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
            | Effect::DiscardAtRandom { .. }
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
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::ExchangeControl(..)
            | Effect::DealDamageSplit { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::DealDamageToThemselves(_)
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
            | Effect::WinGame(_)
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::LoseGame(_)
            | Effect::ControlPlayer(..)
            | Effect::RestartGame { .. }
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::ExtraTurn(..) => None,
        }
    }
}
