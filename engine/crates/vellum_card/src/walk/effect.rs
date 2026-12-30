//! Walking an [`Effect`] tree and collecting the subtypes its instructions name.

use crate::characteristics::{BasicLandTypes, Subtypes};
use crate::continuous::Modification;
use crate::counter::CounterKind;
use crate::effect::{Amount, Branches, Effect};
use crate::words::Words;

use super::{Node, Visit};

impl Effect {
    /// The subtypes named in its modifications and text changes.
    #[allow(clippy::too_many_lines)]
    pub(super) fn subtypes(&self) -> Subtypes {
        let found = std::cell::RefCell::new(Subtypes::NONE);
        self.any(&|instruction| {
            let mut found = found.borrow_mut();
            match instruction {
                Effect::PutOntoBattlefield(onto) | Effect::PutOntoAttached { put: onto, .. } => {
                    for given in onto
                        .changed
                        .iter()
                        .filter_map(Modification::granted_subtypes)
                    {
                        *found = found.union(given);
                    }
                }
                Effect::Modify { modifications, .. } => {
                    for given in modifications
                        .iter()
                        .filter_map(Modification::granted_subtypes)
                    {
                        *found = found.union(given);
                    }
                }
                Effect::Choice(crate::ChoiceEffect::ModifyOneOf { options, .. }) => {
                    let all = options.iter().copied().flatten();
                    for given in all.filter_map(Modification::granted_subtypes) {
                        *found = found.union(given);
                    }
                }
                Effect::ChangeRule { rule, .. } => {
                    let changed = rule.what.graveyard_casts().map_or(&[][..], |c| c.changed);
                    for given in changed.iter().filter_map(Modification::granted_subtypes) {
                        *found = found.union(given);
                    }
                }
                Effect::Amass { army, .. } => {
                    *found = found
                        .with(crate::Subtype::Army)
                        .with(army.subtype.read(&Words::NONE));
                }
                Effect::Assimilate(_) => *found = found.with(crate::Subtype::Borg),
                Effect::Choice(crate::ChoiceEffect::ChooseSecretly { among, .. }) => {
                    *found = among.iter().copied().fold(*found, Subtypes::with);
                }
                Effect::ChangeText { words, .. } if words.land_types() => {
                    *found = (BasicLandTypes::ALL.subtypes()).fold(*found, Subtypes::with);
                }
                Effect::ChangeText {
                    words: crate::TextWords::CreatureTypesTo(to),
                    ..
                } => *found = found.with(to.read(&Words::NONE)),
                // A change of color words makes no subtype word read otherwise, and one of creature
                // types makes them read as types that other cards name, or as one that none does.
                Effect::ChangeText { .. }
                | Effect::ModifyByChoice(_)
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
                | Effect::RegenerateThen { .. }
                | Effect::RemoveAllDamage(_)
                | Effect::Tap(_)
                | Effect::Untap(_)
                | Effect::SwapTapped(_)
                | Effect::SkipNextUntap(_)
                | Effect::Unattach(_)
                | Effect::ReattachAura { .. }
                | Effect::ReattachEachToChosenOpponent(_)
                | Effect::AttachToPlayer { .. }
                | Effect::PutOntoAttachedToPlayer { .. }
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
                | Effect::Keyword(_)
                | Effect::ManifestDread(_)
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
                | Effect::EquipPlaneswalker(_)
                | Effect::ReplaceDamage { .. }
                | Effect::ReplaceUntil { .. }
                | Effect::ReplaceNextDraw { .. }
                | Effect::ChangeMana { .. }
                | Effect::GrantCardAbility(_)
                | Effect::GainGraveyardCast { .. }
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
                | Effect::ControlPlayerBy { .. }
                | Effect::RestartGame { .. }
                | Effect::CumulativeUpkeep
                | Effect::OnStack(_)
                | Effect::EndTurn
                | Effect::AdditionalStep(_)
                | Effect::AdditionalStepPhases(..)
                | Effect::AdditionalPhases { .. }
                | Effect::PhasesAfterSecondMain(_)
                | Effect::ExtraTurn(..) => {}
            }
            false
        });
        found.into_inner()
    }

    /// The counters each permanent this instruction puts onto the battlefield or creates enters
    /// with ([`crate::Arrival::counters`]).
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "only these three put permanents onto the battlefield with counters"
    )]
    pub(crate) const fn arrival_counters(&self) -> &'static [(CounterKind, Amount)] {
        match self {
            Effect::PutOntoBattlefield(put)
            | Effect::PutOntoAttached { put, .. }
            | Effect::Bring(
                crate::Bring::ReturnCountedByType { put, .. }
                | crate::Bring::ReturnCountedByFilter { put, .. }
                | crate::Bring::PutBlocking { put, .. },
            ) => put.counters,
            Effect::CreateTokens { arrival, .. } => arrival.counters,
            Effect::CreateCopies { arrival, .. }
            | Effect::Bring(
                crate::Bring::SizedTokensArriving(_, arrival)
                | crate::Bring::TokenWithSizeArriving { arrival, .. },
            ) => arrival.counters,
            _ => &[],
        }
    }

    /// The kind of counter this instruction itself places on an object or player, if any, but
    /// for those a permanent enters with (`arrival_counters`).
    /// Exhaustive so every new [`Effect`] variant must be classified.
    #[allow(clippy::too_many_lines)]
    pub fn placed_counter(&self) -> Option<CounterKind> {
        match self {
            Effect::Keyword(keyword) => keyword.placed_counter(),
            Effect::AddCounters { kind, .. }
            | Effect::DistributeCounters { kind, .. }
            | Effect::DistributeCountersBy { kind, .. }
            | Effect::AddPlayerCounters { kind, .. }
            | Effect::AddCountersUpTo { kind, .. }
            | Effect::AddCountersToBoth { kind, .. }
            | Effect::EntersWithAdditional { kind, .. }
            | Effect::Choice(
                crate::ChoiceEffect::Counters(crate::CounterChoice::PutUpTo { kind, .. }
                | crate::CounterChoice::PutOrRemoveCounter {
                    kind, ..
                })
                | crate::ChoiceEffect::Joint(crate::JointChoice::CountersOnChosen { kind, .. }),
            )
            // Counters a permanent is given as it enters, as a stun counter on a found land.
            | Effect::Search {
                found:
                    crate::Found::TappedWithCounters { kind, .. }
                    | crate::Found::OntoBattlefieldWithCounted { kind, .. }
                    | crate::Found::OntoBattlefieldWithCounters { kind, .. },
                ..
            }
            | Effect::SearchZones {
                found: crate::Found::OntoBattlefieldWithCounted { kind, .. },
                ..
            }
            | Effect::PreventDamage {
                prevention:
                    crate::Prevention::AllThen(
                        crate::Follow::Counters(kind) | crate::Follow::CountersOfDamage(kind),
                    ),
                ..
            } => Some(*kind),
            Effect::Choice(crate::ChoiceEffect::Counters(crate::CounterChoice::TimeTravel(_))) => {
                Some(CounterKind::Time)
            }
            Effect::Dig { take, .. } => dig_placed_counters(take)[0],
            Effect::CreateTokensWithCounters(made) => Some(made.kind),
            Effect::Earthbend { .. }
            | Effect::Assimilate(_)
            | Effect::Monstrosity(_)
            | Effect::Adapt(_) => Some(CounterKind::PlusOne),
            Effect::MoveCounter { kind, .. } => *kind,
            Effect::ReturnTransformed { counters, .. } => counters.map(|(kind, _)| kind),
            // Doubling counters, and putting as many as another object has, only adds counters
            // of a kind already present; removing or paying counters places none.
            Effect::DoubleCounters { .. }
            | Effect::DoublePlayerCounters { .. }
            | Effect::MoveOneOfEachMissingCounter { .. }
            | Effect::MoveSomeCounters { .. }
            | Effect::PutCountersOf { .. }
            | Effect::PutOneOfEachTriggeredCounterKind(_)
            | Effect::PutTriggeredCounters(_)
            | Effect::RemoveCounters { .. }
            | Effect::RemovePlayerCounters { .. }
            | Effect::RemoveAllCounters(_)
            | Effect::RemoveAllCountersFrom(_)
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPay { .. }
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
            | Effect::RegenerateThen { .. }
            | Effect::RemoveAllDamage(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutOntoAttachedToPlayer { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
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
            | Effect::Transform(_)
            | Effect::Meld(_) | Effect::MeldAttacking(_)
            | Effect::Flip(_) | Effect::BecomeBlocked(_)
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
            | Effect::CreateSizedTokens(_)
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(_)
            | Effect::Amass { .. }
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
            | Effect::Mana(_)
            | Effect::Modify { .. }
            | Effect::ModifyByChoice(_)
            | Effect::ChangeText { .. }
            | Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::LinkChosen | Effect::NoteLifeLost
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
            | Effect::DealDamageFromExcess { .. } | Effect::DealDamageFrom { .. }
            | Effect::Fight(..) | Effect::MutualDamage { .. } | Effect::DealDamageToThemselves(_) | Effect::DealDamageByEach { .. }
            | Effect::Attach { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::ChangeRule { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::ReplaceNextDraw { .. }
            | Effect::ChangeMana { .. }
            | Effect::GrantCardAbility(_) | Effect::GainGraveyardCast { .. }
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::UntapUpTo { .. }
            | Effect::Delay { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateTokensOfEach { .. }
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateTokensAttachedToPlayer { .. }
            | Effect::CreateCopies { .. }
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
            | Effect::ControlPlayerBy { .. }
            | Effect::RestartGame { .. }
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::EndTurn
            // Several kinds, each of which `walk` visits.
            | Effect::AddCounterOfChoice { .. }
            | Effect::AddRandomMissingCounter { .. }
            | Effect::AddCounterKinds { .. }
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(_)
            | Effect::ExtraTurn(..) => None,
        }
    }

    #[allow(clippy::too_many_lines)] // One exhaustive match over what an instruction holds.
    pub fn walk(&self, visit: Visit) {
        let arriving = self.arrival_counters().iter().map(|&(kind, _)| kind);
        for kind in self.placed_counter().into_iter().chain(arriving) {
            visit(Node::PlacedCounter(kind));
        }
        for (_, amount) in self.arrival_counters() {
            amount.walk(visit);
        }
        if let &Effect::Dig { take, .. } = self
            && let Some(kind) = dig_placed_counters(&take)[1]
        {
            visit(Node::PlacedCounter(kind));
        }
        if let &Effect::AddCounterOfChoice { kinds, .. }
        | &Effect::AddRandomMissingCounter { kinds, .. } = self
        {
            for &kind in kinds {
                visit(Node::PlacedCounter(kind));
            }
        }
        if let &Effect::Keyword(&crate::KeywordEffect::CopyKeywordCounters { keywords, .. }) = self
        {
            for kind in crate::KeywordEffect::copied_counters(keywords) {
                visit(Node::PlacedCounter(kind));
            }
        }
        if let &Effect::Choice(crate::ChoiceEffect::Counters(
            crate::CounterChoice::PutCounterSacrificeRest { kind, .. },
        )) = self
        {
            visit(Node::PlacedCounter(kind));
        }
        if let &Effect::AddCounterKinds { kinds, .. }
        | &Effect::Choice(crate::ChoiceEffect::Counters(
            crate::CounterChoice::AddCountersOfChoice { options: kinds, .. },
        )) = self
        {
            for &(kind, _) in kinds {
                visit(Node::PlacedCounter(kind));
            }
        }
        let operands = self.operands();
        for players in [operands.players, operands.others].into_iter().flatten() {
            players.walk(visit);
        }
        for objects in [operands.objects, operands.to].into_iter().flatten() {
            objects.walk(visit);
        }
        for amount in [operands.amount, operands.size].into_iter().flatten() {
            amount.walk(visit);
        }
        for filter in [operands.filter, operands.also].into_iter().flatten() {
            filter.walk(visit);
        }
        if let &Effect::Bring(crate::Bring::ReturnCountedByFilter { only, .. }) = self {
            for (_, filter) in only {
                filter.walk(visit);
            }
        }
        if let &Effect::Choice(
            crate::ChoiceEffect::SacrificeInChosenOrder { filters, .. }
            | crate::ChoiceEffect::ChooseOneOfEach { among: filters, .. }
            | crate::ChoiceEffect::EachPlayerChoosesOneOfEach { among: filters, .. },
        ) = self
        {
            for filter in filters {
                filter.walk(visit);
            }
        }
        if let &Effect::Choice(crate::ChoiceEffect::ReturnByPermanentType { .. }) = self {
            for filter in &crate::PERMANENT_TYPE_FILTERS {
                filter.walk(visit);
            }
        }
        for (to, amount) in operands.parts {
            let to = to.operands();
            if let Some(players) = to.players {
                players.walk(visit);
            }
            if let Some(objects) = to.objects {
                objects.walk(visit);
            }
            amount.walk(visit);
        }
        if let Some(condition) = operands.condition {
            condition.walk(visit);
        }
        // It reads how many counters its objects have, as an amount of any one kind does.
        if let &Effect::PutCountersOf { from, .. } = self {
            crate::Amount::Counters(from, CounterKind::PlusOne).walk(visit);
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                for effect in effects {
                    effect.walk(visit);
                }
            }
            Branches::If {
                condition,
                then,
                otherwise,
            } => {
                condition.walk(visit);
                then.walk(visit);
                if let Some(otherwise) = otherwise {
                    otherwise.walk(visit);
                }
            }
            Branches::Repeat {
                body,
                condition,
                action,
                times,
            } => {
                body.walk(visit);
                if let Some(times) = times {
                    times.walk(visit);
                }
                if let Some(condition) = condition {
                    condition.walk(visit);
                }
                if let Some(action) = action {
                    action.walk(visit);
                }
            }
            Branches::FirstWilling(accept, decline) => {
                accept.walk(visit);
                decline.walk(visit);
            }
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => {
                effect.walk(visit);
            }
            Branches::Table(zero_or_less, rows) => {
                for effect in zero_or_less
                    .iter()
                    .chain(rows.iter().flat_map(|row| row.effect))
                {
                    effect.walk(visit);
                }
            }
            Branches::Flips(outcomes) => {
                for effect in outcomes {
                    effect.walk(visit);
                }
            }
            Branches::Single => {
                if let Effect::Reflexive {
                    condition: Some(condition),
                    ..
                } = self
                {
                    condition.walk(visit);
                }
                if let Some((_, terms)) = self.permitted_terms() {
                    if let Some(condition) = terms.only_if {
                        condition.walk(visit);
                    }
                    if let Some(spell) = terms.spell {
                        spell.walk(visit);
                    }
                }
                if let Effect::PermitCastFreeFor { free_for, .. } = self {
                    free_for.walk(visit);
                }
                if let Effect::MayCast { terms, .. } | Effect::MayCastUpTo { terms, .. } = self
                    && let Some(spell) = terms.spell
                {
                    spell.walk(visit);
                }
                if let Effect::ReplaceDamage {
                    rewrite: crate::Rewrite::PlusAmount(amount),
                    ..
                } = self
                {
                    amount.walk(visit);
                }
                if let Effect::ReplaceUntil { replacement, .. } = self
                    && let Some(filter) = replacement.lasting_objects()
                {
                    filter.walk(visit);
                    if let crate::Rewrite::EntersWithCounters(kind, amount) = &replacement.rewrite {
                        visit(Node::PlacedCounter(*kind));
                        amount.walk(visit);
                    }
                    if let Some(of) = replacement.lasting_original() {
                        of.walk(visit);
                    }
                }
                if let Some(restriction) = self.restricted_mana() {
                    restriction.walk(visit);
                }
                if let Effect::PutOntoBattlefield(crate::PutOnto {
                    attacking_if: Some(filter),
                    ..
                }) = self
                {
                    filter.walk(visit);
                }
                for modification in self.modifications() {
                    modification.walk(visit);
                }
            }
        }
    }
}

/// The counter kinds placed on permanents entering via `PutTo::BattlefieldWithCounter` inside
/// an `Effect::Dig`'s `Taken`. Exhaustive so every new `Taken` variant must be classified.
fn dig_placed_counters(take: &crate::Taken) -> [Option<CounterKind>; 2] {
    const fn of_put_to(to: crate::PutTo) -> Option<CounterKind> {
        match to {
            crate::PutTo::BattlefieldWithCounter(kind) => Some(kind),
            crate::PutTo::Hand { .. }
            | crate::PutTo::Battlefield { .. }
            | crate::PutTo::BattlefieldMayTransform
            | crate::PutTo::BattlefieldFaceDown(_)
            | crate::PutTo::Graveyard
            | crate::PutTo::Exile
            | crate::PutTo::LibraryBottom
            | crate::PutTo::BattlefieldOrHand { .. }
            | crate::PutTo::BattlefieldOrHandIf { .. }
            | crate::PutTo::MayEnterMatchingElseHand(_)
            | crate::PutTo::BattlefieldIfElseHand(_)
            | crate::PutTo::BattlefieldLandsTapped
            | crate::PutTo::LandsTappedElseHand
            | crate::PutTo::BattlefieldUnderYours { .. }
            | crate::PutTo::BattlefieldAttachedTo(_)
            | crate::PutTo::BattlefieldAttacking
            | crate::PutTo::CastFreeOrBottom
            | crate::PutTo::RevealOnTop => None,
        }
    }
    match take {
        crate::Taken::Choose(c)
        | crate::Taken::ChooseAmount(c, _)
        | crate::Taken::ChooseRevealed(c)
        | crate::Taken::ChooseLooked(c) => [of_put_to(c.to), None],
        crate::Taken::ChooseThen(a, b)
        | crate::Taken::ChooseThenRevealed(a, b)
        | crate::Taken::ChooseElse(a, b) => {
            let first = of_put_to(a.to);
            let second = of_put_to(b.to);
            if first.is_some() {
                [first, second]
            } else {
                [second, None]
            }
        }
        crate::Taken::ChooseTotal(c) => [of_put_to(c.to), None],
        crate::Taken::ChooseRevealedTotal { choice, .. } => [of_put_to(choice.to), None],
        crate::Taken::OneOfEachThenOne { first, others, .. } => {
            [of_put_to(*first), of_put_to(*others)]
        }
        crate::Taken::OneOfEach(_, to)
        | crate::Taken::RevealAllMatching { to, .. }
        | crate::Taken::RandomRevealed { to, .. } => [of_put_to(*to), None],
        crate::Taken::None
        | crate::Taken::PutIf { .. }
        | crate::Taken::IntoHand(_)
        | crate::Taken::MayTakeRevealed(_)
        | crate::Taken::MayCastFreeBelow(_)
        | crate::Taken::MayCastFree
        | crate::Taken::RevealMayCastBelowOrHand(_)
        | crate::Taken::ExileThenShare { .. }
        | crate::Taken::RevealMayCastFreeAtMost(_)
        | crate::Taken::OneOfEachType
        | crate::Taken::OneOfEachCastNoncreatureType
        | crate::Taken::ExiledOneOfEachType
        | crate::Taken::OneOfEachLooked(_)
        | crate::Taken::OneOfEachColorPair
        | crate::Taken::FaceDown(_)
        | crate::Taken::Alternate { .. }
        | crate::Taken::FaceDownPile { .. }
        | crate::Taken::RevealedPiles { .. }
        | crate::Taken::OneFromRevealedPileRestBottom { .. }
        | crate::Taken::SeparatedBy { .. }
        | crate::Taken::OpponentSeparatesPiles
        | crate::Taken::ExiledPiles { .. }
        | crate::Taken::ExiledFaceDownPile { .. } => [None, None],
    }
}
