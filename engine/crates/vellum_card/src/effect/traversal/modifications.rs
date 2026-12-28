//! The layer modifications an instruction starts.

use super::Effect;
use crate::continuous::Modification;

impl Effect {
    /// The layer modifications this instruction starts.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line per instruction.
    pub const fn modifications(&self) -> &'static [Modification] {
        match *self {
            Effect::Modify { modifications, .. } => modifications,
            Effect::ModifyByChoice(by) => by.choices,
            Effect::Earthbend { .. } => crate::ability::EARTHBEND_BECOMES,
            Effect::Assimilate(_) => super::super::ASSIMILATE_CHANGES,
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
            | Effect::ForLinkedPlayer(_)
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
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepUpToSacrificeRest { .. }
            | Effect::KeepAndSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
            | Effect::KeepByTypeDestroyRest { .. }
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
            | Effect::RemoveAllDamage(_)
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
            | Effect::ControlPlayer(..)
            | Effect::RestartGame { .. }
            | Effect::CumulativeUpkeep
            | Effect::OnStack(_)
            | Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(_)
            | Effect::ExtraTurn(..) => &[],
        }
    }
}
