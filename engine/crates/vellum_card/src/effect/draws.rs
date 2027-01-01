//! [`Effect::drawers`]: which players carrying out an effect may make draw a card.

use super::{ChoiceEffect, Effect, JointChoice, Players};
use crate::{CounterEffect, DamageInstruction, TurnEffect};

/// Which players carrying out an effect may make draw a card, so that a card with miracle may
/// be revealed as it is drawn (see CR 702.94a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawers {
    /// No player draws.
    Nobody,
    /// Only the effect's controller draws ("you draw").
    Controller,
    /// Any player may draw.
    Anyone,
}

impl Drawers {
    /// The players either of two effects may make draw.
    #[must_use]
    pub const fn or(self, other: Drawers) -> Drawers {
        match (self, other) {
            (Drawers::Anyone, _) | (_, Drawers::Anyone) => Drawers::Anyone,
            (Drawers::Controller, _) | (_, Drawers::Controller) => Drawers::Controller,
            (Drawers::Nobody, Drawers::Nobody) => Drawers::Nobody,
        }
    }
}

impl Effect {
    /// Which players carrying this out may make draw a card. A sequence or a branch may make
    /// a player draw when an instruction inside it does.
    pub fn drawers(&self) -> Drawers {
        let found = core::cell::Cell::new(Drawers::Nobody);
        self.any(&|effect| {
            let yours = matches!(
                effect,
                Effect::Draw {
                    player: Players::You,
                    ..
                } | Effect::DrawUpTo {
                    player: Players::You,
                    ..
                }
            );
            let drawers = if yours {
                Drawers::Controller
            } else if effect.draws_itself() {
                Drawers::Anyone
            } else {
                Drawers::Nobody
            };
            found.set(found.get().or(drawers));
            found.get() == Drawers::Anyone
        });
        found.get()
    }

    /// Whether this instruction, not one inside it, may make a player draw a card. One that
    /// does so only later, as a delayed or reflexive trigger, or a room of a dungeon does, does
    /// not: that resolves apart. Putting a card into a hand other than by drawing it, as a dig
    /// or a search does, is no draw.
    pub fn draws_itself(&self) -> bool {
        match *self {
            Effect::Keyword(keyword) => keyword.draws_itself(),
            Effect::Draw { .. }
            | Effect::DrawUpTo { .. }
            // A subgame or a restarted game plays out whatever its cards do.
            | Effect::Subgame
            | Effect::Turn(TurnEffect::RestartGame { .. })
            // Each player who says so draws as this instruction is carried out.
            | Effect::Choice(ChoiceEffect::Joint(
                JointChoice::DrawThenGain { .. } | JointChoice::DrawThenOffer { .. },
            )) => true,
            Effect::AddCounters { .. } |
Effect::Counters(CounterEffect::AddCounterOfChoice { .. } |
CounterEffect::AddRandomMissingCounter { .. } |
CounterEffect::DistributeCounters { .. } |
CounterEffect::DistributeCountersBy { .. } | CounterEffect::DoubleCounters {
.. } | CounterEffect::DoublePlayerCounters { .. } |
CounterEffect::MoveCounter { .. } |
CounterEffect::MoveOneOfEachMissingCounter { .. } |
CounterEffect::MoveSomeCounters { .. } | CounterEffect::PutCountersOf { .. } |
CounterEffect::AddCountersToBoth { .. } | CounterEffect::AddCounterKinds { ..
} | CounterEffect::PutOneOfEachTriggeredCounterKind(_) |
CounterEffect::PutTriggeredCounters(_) | CounterEffect::AddCountersBy { .. } | CounterEffect::AddCountersUpTo { .. }
| CounterEffect::EntersWithAdditional { .. } |
CounterEffect::RemoveAllCounters(_) | CounterEffect::RemoveAllCountersFrom(_)
| CounterEffect::RemoveCounters { .. } | CounterEffect::RemovePlayerCounters {
.. }) | Effect::Earthbend { .. } | Effect::Assimilate(_) |
Effect::MarkAbilityUsed | Effect::ItBecomes(_) | Effect::Proliferate |
Effect::Mana(_) | Effect::AddPlayerCounters { .. } |
Effect::Turn(TurnEffect::AdditionalPhases { .. } |
TurnEffect::PhasesAfterSecondMain(_) | TurnEffect::AdditionalStep(_) |
TurnEffect::AdditionalStepPhases(..) | TurnEffect::ControlPlayer(..) |
TurnEffect::ControlPlayerBy { .. } | TurnEffect::EndTurn |
TurnEffect::ExtraTurn(..) | TurnEffect::LoseGame(_) |
TurnEffect::ReverseTurnOrder | TurnEffect::WinGame(_) | TurnEffect::DrawGame)
| Effect::Amass { .. } | Effect::Attach { .. } | Effect::AttachToPlayer { .. }
| Effect::EquipPlaneswalker(_) | Effect::BecomeCopy { .. } |
Effect::ReplaceDamage { .. } | Effect::ReplaceUntil { .. } |
Effect::ReplaceNextDraw { .. } | Effect::ChangeMana { .. } |
Effect::ChangeRule { .. } | Effect::ChangeText { .. } | Effect::Choose { .. }
| Effect::ChooseAtRandom(_) | Effect::ChooseRandomUpTo { .. } |
Effect::ChooseFor(_) | Effect::ChooseCards { .. } | Effect::ChooseValue { .. }
| Effect::Choice(_) | Effect::CopySpell { .. } | Effect::Counter(_) |
Effect::CounterInto { .. } | Effect::CreateCopies { .. } |
Effect::CreateTokens { .. } | Effect::CreateTokensTogether(..) |
Effect::CreateTokensOfEach { .. } | Effect::CreateSizedTokens(_) |
Effect::CreateTokensWithCounters(_) | Effect::CreateTokensBlocking(_) |
Effect::CreateTokensAttachedToPlayer { .. } | Effect::CumulativeUpkeep |
Effect::OnStack(_) | Effect::DealDamage { .. } |
Effect::Damage(DamageInstruction::DealDamageToEach { .. } |
DamageInstruction::DealDamageExcess { .. } |
DamageInstruction::DealDamageUnpreventable { .. } |
DamageInstruction::DealDamageUnstoppable { .. } | DamageInstruction::DealDamageSplit {
.. } | DamageInstruction::DamageTargetAndCreatures { .. } |
DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. } |
DamageInstruction::DealDamageFromExcess { .. } | DamageInstruction::DealDamageFrom { ..
} | DamageInstruction::DealDamageToThemselves(_) | DamageInstruction::DealDamageByEach {
.. } | DamageInstruction::PreventDamage { .. }) | Effect::Delay { .. } |
Effect::Destroy { .. } | Effect::Dig { .. } | Effect::Discard { .. } |
Effect::DiscardAtRandom { .. } | Effect::DiscardAnyNumberAtRandom { .. } |
Effect::DiscardCards(_) | Effect::DiscardUpTo { .. } | Effect::Monstrosity(_)
| Effect::Adapt(_) | Effect::NoteLifeTotal(_) | Effect::LinkPlayer(_) |
Effect::ForLinkedPlayer(_) | Effect::OwnersPut(_) | Effect::LinkChosen |
Effect::NoteLifeLost | Effect::GainLinkedLife | Effect::ExchangeLife { .. } |
Effect::ExchangeLifeAndPower { .. } | Effect::ExchangeLifeAndToughness { .. }
| Effect::ExchangeLifeBetween(_) | Effect::ExchangeControl(..) |
Effect::SacrificeAndReturn { .. } | Effect::ExchangeRulesText(..) |
Effect::Fight(..) | Effect::MutualDamage { .. } | Effect::Exile(_) |
Effect::Airbend(_) | Effect::ExileLinked(_) | Effect::ExileUntil { .. } |
Effect::ExileUntilThisLeaves(_) | Effect::Explore(_) | Effect::Discover { .. }
| Effect::Fateseal { .. } | Effect::Flip(_) | Effect::BecomeBlocked(_) |
Effect::TurnFaceUp(_) | Effect::TurnFaceDown(_) | Effect::Doors { .. } |
Effect::FlipCoin(_) | Effect::Throw(_) | Effect::ForEachObject { .. } |
Effect::ForEachTarget { .. } | Effect::ForEachColor(_) |
Effect::WithSavedCount(..) | Effect::OneOf(_) | Effect::ForEachPlayer { .. } |
Effect::FirstWilling(..) | Effect::FirstToPay { .. } |
Effect::GainGraveyardCast { .. } | Effect::GrantCardAbility(_) |
Effect::GainLife { .. } | Effect::GetEmblem { .. } | Effect::Goad(_) |
Effect::GrantTrigger { .. } | Effect::If { .. } | Effect::LookAt { .. } |
Effect::LoseLife { .. } | Effect::LoseLifeUnlessEach { .. } |
Effect::SetLife { .. } | Effect::ManifestDread(_) | Effect::May { .. } |
Effect::MayCast { .. } | Effect::MayCastUpTo { .. } | Effect::MayPayAnyLife {
.. } | Effect::MayPayUpTo { .. } | Effect::MayPayAnyTimes { .. } |
Effect::MayPayBoundedX { .. } | Effect::MayPayAnyCounters { .. } |
Effect::MayPay { .. } | Effect::Meld(_) | Effect::MeldAttacking(_) |
Effect::Mill { .. } | Effect::Manifest(_) | Effect::Modify { .. } |
Effect::ModifyByChoice(_) | Effect::Mutate(_) | Effect::PermitCast { .. } |
Effect::PermitCastFreeFor { .. } | Effect::PhaseOut(_) |
Effect::PhaseOutUntilThisLeaves { .. } | Effect::PutAnyOnBottom { .. } |
Effect::ExchangeZones(_) | Effect::PutBack { .. } |
Effect::PutIntoGraveyard(_) | Effect::PutIntoLibrary { .. } |
Effect::PutOntoBattlefield(_) | Effect::PutOntoAttached { .. } |
Effect::PutOntoAttachedToPlayer { .. } | Effect::Reflexive { .. } |
Effect::Regenerate(_) | Effect::RegenerateThen(_) | Effect::RemoveAllDamage(_)
| Effect::Repeat { .. } | Effect::ReturnToBattlefield(_) |
Effect::ReturnToHand(_) | Effect::ReturnTransformed { .. } |
Effect::ReturnTransformedAttached(_) | Effect::ReturnFlipped(_) |
Effect::ReturnWithLandsTapped(_) | Effect::Reveal(_) | Effect::RevealUntil {
.. } | Effect::RevealUntilCounted { .. } | Effect::Sacrifice(_) |
Effect::Keep(_) | Effect::SacrificeChosen { .. } | Effect::Scry { .. } |
Effect::Search { .. } | Effect::SearchZones { .. } | Effect::Sequence(_) |
Effect::RollDie(crate::Roll { .. }) | Effect::RollAgain |
Effect::SetPrepared { .. } | Effect::Shuffle { .. } | Effect::ChangeSpeed { ..
} | Effect::ShuffleInto { .. } | Effect::ShuffleTogether { .. } |
Effect::Surveil { .. } | Effect::TakeDesignation { .. } | Effect::Tap(_) |
Effect::SwapTapped(_) | Effect::SkipNextUntap(_) | Effect::Unattach(_) |
Effect::ReattachAura { .. } | Effect::ReattachEachToChosenOpponent(_) |
Effect::ExiledInstead { .. } | Effect::Transform(_) | Effect::Unless { .. } |
Effect::UnlessAny { .. } | Effect::EachMayPay { .. } | Effect::Untap(_) |
Effect::UntapUpTo { .. } | Effect::VentureIntoUndercity { .. } |
Effect::Venture { .. } | Effect::RingTempts(_) | Effect::Wish { .. } |
Effect::Bring(_) => false,
        }
    }
}
