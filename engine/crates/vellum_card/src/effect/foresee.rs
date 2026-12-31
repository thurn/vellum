//! What can be foreseen of a spell's instructions before it resolves, for
//! [`Condition::WouldDestroy`]: which kind each instruction is ([`Effect::foresee`]), and which
//! results of earlier instructions it reads ([`ResultsRead`]).

#[cfg(doc)]
use super::Condition;
use super::{Effect, KeywordEffect, LibraryPosition, Objects, Regeneration};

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
            // Chance decides: a destruction in one of the results is a random one.
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::AddRandomMissingCounter { .. }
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
            // They read or show a hidden card.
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
            // Another game, or the end of this one's instructions.
            | Effect::Subgame
            | Effect::EndTurn
            | Effect::RestartGame { .. }
            // Done only if the player would draw later.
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
            | Effect::DealDamageToEach { .. }
            | Effect::DealDamageExcess { .. }
            | Effect::DealDamageUnpreventable { .. }
            | Effect::DealDamageUnstoppable { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::DealDamageToThemselves(_)
            | Effect::DealDamageByEach(..)
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageSplit { .. }
            | Effect::DealDamageToPlayerOrPlaneswalker { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::PreventDamage { .. }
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
            | Effect::AddCounterOfChoice { .. }
            | Effect::AddCounters { .. }
            | Effect::AddCountersToBoth { .. }
            | Effect::AddCounterKinds { .. }
            | Effect::AddCountersUpTo { .. }
            | Effect::EntersWithAdditional { .. }
            | Effect::DistributeCounters { .. }
            | Effect::DistributeCountersBy { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::RemoveCounters { .. }
            | Effect::RemovePlayerCounters { .. }
            | Effect::RemoveAllCounters(_)
            | Effect::RemoveAllCountersFrom(_)
            | Effect::DoubleCounters { .. }
            | Effect::DoublePlayerCounters { .. }
            | Effect::MoveCounter { .. }
            | Effect::PutCountersOf { .. }
            | Effect::MoveOneOfEachMissingCounter { .. }
            | Effect::MoveSomeCounters { .. }
            | Effect::PutOneOfEachTriggeredCounterKind(_)
            | Effect::PutTriggeredCounters(_)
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
            // What a triggered ability does later is no destruction by the spell.
            | Effect::Delay { .. }
            | Effect::GrantTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::GetEmblem { .. }
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::WinGame(_)
            | Effect::LoseGame(_)
            | Effect::DrawGame
            | Effect::ControlPlayer(..)
            | Effect::ControlPlayerBy { .. }
            | Effect::ExtraTurn(..)
            | Effect::AdditionalStep(_)
            | Effect::AdditionalStepPhases(..)
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(_)
            | Effect::ReverseTurnOrder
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
