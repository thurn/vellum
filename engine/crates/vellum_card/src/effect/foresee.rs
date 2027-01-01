//! What can be foreseen of a spell's instructions before it resolves, for
//! [`Condition::WouldDestroy`]: which kind each instruction is ([`Effect::foresee`]), and which
//! results of earlier instructions it reads ([`ResultsRead`]).

#[cfg(doc)]
use super::Condition;
use super::{Effect, KeywordEffect, LibraryPosition, Objects, Regeneration};
use crate::{CounterEffect, DamageInstruction, TurnEffect};

mod nested;
mod results;
pub use results::ResultsRead;

/// What an instruction is to someone who asks whether its spell would destroy something, without
/// resolving the spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreseen {
    /// It destroys permanents itself ([`Effect::destroys`]).
    Destroys,
    /// It holds other instructions, which are followed one by one.
    Branches,
    /// It asks nobody anything, uses no randomness and reads or shows no hidden card, so it can be
    /// carried out on a copy of the game.
    CarriedOut,
    /// It can't be foreseen, and is left out.
    Skipped,
}

impl Effect {
    /// Which kind of instruction this is to [`Condition::WouldDestroy`]. A new variant doesn't
    /// compile until it has a kind here. One that may ask a player something, as
    /// [`Effect::asks`] says, is left out whatever its arm says.
    pub const fn foresee(&self) -> Foreseen {
        let kind = self.kind_foreseen();
        if matches!(kind, Foreseen::CarriedOut) && self.asks() {
            return Foreseen::Skipped;
        }
        kind
    }

    /// The permanents this destroys itself, and whether they can be regenerated: of every
    /// instruction that is [`Foreseen::Destroys`], and of no other.
    pub const fn destroys(&self) -> Option<(Objects, Regeneration)> {
        if let Effect::Destroy {
            objects,
            regeneration,
        } = *self
        {
            return Some((objects, regeneration));
        }
        if let Effect::Keyword(&KeywordEffect::DestroyThenDamageByPower { objects, .. }) = *self {
            return Some((objects, Regeneration::Allowed));
        }
        None
    }

    #[allow(clippy::too_many_lines, reason = "one exhaustive match")]
    const fn kind_foreseen(&self) -> Foreseen {
        match self {
            Effect::Destroy { .. } => Foreseen::Destroys,
            Effect::Sequence(_)
            | Effect::If { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForEachObject { .. }
            | Effect::ForEachTarget { .. }
            | Effect::ForLinkedPlayer(_)
            | Effect::OwnersPut(_)
            | Effect::WithSavedCount(..)
            | Effect::Repeat { .. } => Foreseen::Branches,
            Effect::Keyword(keyword) => keyword.foresee(),
            Effect::Choice(choice) => choice.foresee(),
            Effect::OnStack(instruction) => instruction.foresee(),
            Effect::Bring(bring) => bring.foresee(),
            Effect::Keep(keep) => keep.foresee(),
            Effect::Mana(gain) => gain.foresee(),
            // A player decides whether, or which of them, is done: a destruction among them happens
            // only if a choice is made.
            Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::EachMayPay { .. }
            | Effect::CumulativeUpkeep
            | Effect::FirstWilling(..)
            | Effect::FirstToPay { .. }
            | Effect::ForEachColor(_)
            | Effect::OneOf(_)
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::ChooseValue { .. }
            | Effect::SacrificeChosen { .. }
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPay { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::Discard { .. }
            | Effect::DiscardUpTo { .. }
            | Effect::DrawUpTo { .. }
            | Effect::UntapUpTo { .. }
            | Effect::ModifyByChoice(_)
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Counters(CounterEffect::AddRandomMissingCounter { .. })
            | Effect::FlipCoin(_)
            | Effect::RollDie(_)
            | Effect::RollAgain
            | Effect::Throw(_)
            | Effect::Shuffle { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::PutIntoLibrary {
                position: LibraryPosition::BottomRandom,
                ..
            }
            | Effect::LookAt { .. }
            | Effect::Reveal(_)
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::ExileUntil { .. }
            | Effect::Discover { .. }
            | Effect::Dig { .. }
            | Effect::Fateseal { .. }
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::Wish { .. }
            | Effect::Draw { .. }
            | Effect::Mill { .. }
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::Manifest(_)
            | Effect::ManifestDread(_)
            | Effect::DiscardCards(_)
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ExchangeZones(_)
            | Effect::TurnFaceUp(_)
            | Effect::Subgame
            | Effect::Turn(TurnEffect::EndTurn | TurnEffect::RestartGame { .. })
            | Effect::ReplaceNextDraw { .. } => Foreseen::Skipped,
            Effect::ChooseFor(_)
            | Effect::Counter(_)
            | Effect::CounterInto { .. }
            | Effect::CopySpell { .. }
            | Effect::Regenerate(_)
            | Effect::RegenerateThen { .. }
            | Effect::RemoveAllDamage(_)
            | Effect::Tap(_)
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::Untap(_)
            | Effect::Exile(_)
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
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
            | Effect::BecomeBlocked(_)
            | Effect::ReturnFlipped(_)
            | Effect::ReturnWithLandsTapped(_)
            | Effect::TurnFaceDown(_)
            | Effect::Doors { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::Amass { .. }
            | Effect::Airbend(_)
            | Effect::Assimilate(_)
            | Effect::Earthbend { .. }
            | Effect::DealDamage { .. }
            | Effect::Damage(
                DamageInstruction::DealDamageToEach { .. }
                | DamageInstruction::DealDamageExcess { .. }
                | DamageInstruction::DealDamageUnpreventable { .. }
                | DamageInstruction::DealDamageUnstoppable { .. }
                | DamageInstruction::DealDamageFrom { .. }
                | DamageInstruction::DealDamageToThemselves(_)
                | DamageInstruction::DealDamageByEach(..)
                | DamageInstruction::DealDamageFromExcess { .. }
                | DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. }
                | DamageInstruction::PreventDamage { .. },
            )
            | Effect::GainLife { .. }
            | Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::LinkChosen
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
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
            | Effect::Mutate(_)
            | Effect::Counters(
                CounterEffect::AddCounterOfChoice { .. }
                | CounterEffect::AddCountersToBoth { .. }
                | CounterEffect::AddCounterKinds { .. }
                | CounterEffect::AddCountersBy { .. }
                | CounterEffect::AddCountersUpTo { .. }
                | CounterEffect::EntersWithAdditional { .. }
                | CounterEffect::DistributeCounters { .. }
                | CounterEffect::DistributeCountersBy { .. }
                | CounterEffect::RemoveCounters { .. }
                | CounterEffect::RemovePlayerCounters { .. }
                | CounterEffect::RemoveAllCounters(_)
                | CounterEffect::RemoveAllCountersFrom(_)
                | CounterEffect::DoubleCounters { .. }
                | CounterEffect::DoublePlayerCounters { .. }
                | CounterEffect::MoveCounter { .. }
                | CounterEffect::PutCountersOf { .. }
                | CounterEffect::MoveOneOfEachMissingCounter { .. }
                | CounterEffect::MoveSomeCounters { .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                | CounterEffect::PutTriggeredCounters(_),
            )
            | Effect::AddCounters { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::Proliferate
            | Effect::Modify { .. }
            | Effect::ChangeText { .. }
            | Effect::ExchangeControl(..)
            | Effect::SacrificeAndReturn { .. }
            | Effect::ExchangeRulesText(..)
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::Attach { .. }
            | Effect::AttachToPlayer { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
            | Effect::ReattachEachToChosenOpponent(_)
            | Effect::ChangeRule { .. }
            | Effect::Goad(_)
            | Effect::ChangeMana { .. }
            | Effect::ReplaceDamage { .. }
            | Effect::ReplaceUntil { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::GrantCardAbility(_)
            | Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::Delay { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::Turn(
                TurnEffect::WinGame(_)
                | TurnEffect::LoseGame(_)
                | TurnEffect::DrawGame
                | TurnEffect::ControlPlayer(..)
                | TurnEffect::ControlPlayerBy { .. }
                | TurnEffect::ExtraTurn(..)
                | TurnEffect::AdditionalStep(_)
                | TurnEffect::AdditionalStepPhases(..)
                | TurnEffect::AdditionalPhases { .. }
                | TurnEffect::PhasesAfterSecondMain(_)
                | TurnEffect::ReverseTurnOrder,
            )
            | Effect::SetPrepared { .. }
            | Effect::MarkAbilityUsed
            | Effect::SkipNextUntap(_)
            | Effect::SwapTapped(_)
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::ItBecomes(_)
            | Effect::ChangeSpeed { .. }
            | Effect::RingTempts(_)
            | Effect::ExiledInstead { .. } => Foreseen::CarriedOut,
        }
    }
}
