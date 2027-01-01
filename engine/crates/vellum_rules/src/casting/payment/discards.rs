//! How many cards an effect has a player discard, for the question that offers to avoid it, and
//! the discard of several cards that avoids one.
//!
//! Implements: none. Reads and pays for an effect that its parent module offers to prevent.

use vellum_card::{CounterEffect, DamageInstruction, Effect, Filter, Place, TurnEffect};

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// "Unless you discard two cards": whether `player` discarded `n` cards that `filter` accepts, all
/// at once, so that the effect does not happen. One question, a yes or no about those cards
/// ([`Part::Whether`]) and then a pick of each. A player with fewer such cards can't pay and
/// isn't asked (see [CR 118.3]): "A player can't pay a cost without having the necessary resources
/// to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn unless_several<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    n: u8,
) -> Result<bool, Stop> {
    if rule_change::cant_cause_discard(run.state(), run.scene().t, player, run.you()) {
        return Ok(false);
    }
    let state = run.state();
    let hand = state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
    let mut left = super::either::accepted(run, player, filter, hand);
    if run.state().unstacked(left).count() < u32::from(n) {
        return Ok(false);
    }
    let prompt = |left: u8| Prompt::new(Purpose::Discard).most(u16::from(left));
    let (game, resolution) = run.resolving();
    let chosen = resolution.described_by(filter, |resolution| {
        let whether = prompt(n).part(Part::Whether);
        if !choices::yes_no(game, resolution, player, whether, left)? {
            return Ok(None);
        }
        let mut chosen = Bitboard::EMPTY;
        for remaining in (1..=n).rev() {
            let card = choices::pick_shown(game, resolution, player, left, prompt(remaining))?;
            left.remove(card);
            chosen.insert(card);
        }
        Ok::<_, Stop>(Some(chosen))
    })?;
    let Some(chosen) = chosen else {
        return Ok(false);
    };
    discard::run_as_cost(run, chosen, |run| discard::discard_batch(run, chosen))?;
    Ok(true)
}

/// "Unless its controller discards their hand": whether `player` did, so that the effect does
/// not happen. The question is about the spell that a no would counter, and counts the cards to
/// lose. An empty hand may still be discarded (see [CR 118.5]): "Some costs are represented by
/// {0}, or are reduced to {0}. The action necessary for a player to pay such a cost is the
/// player's acknowledgment that they are paying it."
///
/// [CR 118.5]: https://yawgatog.com/resources/magic-rules/#R1185
#[cold]
#[inline(never)]
pub(super) fn unless_hand<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
) -> Result<bool, Stop> {
    let state = run.state();
    let hand = state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
    if !hand.is_empty()
        && rule_change::cant_cause_discard(run.state(), run.scene().t, player, run.you())
    {
        return Ok(false);
    }
    let about = if let Effect::Counter(spell) = *effect {
        run.scene().objects(spell)
    } else {
        Bitboard::EMPTY
    };
    let prompt = Prompt::new(Purpose::MayPay)
        .count(u16::try_from(run.state().unstacked(hand).count()).map_err(|_| Full::here())?)
        .places(Place::Graveyard, Place::None);
    let (game, resolution) = run.resolving();
    if !choices::yes_no(game, resolution, player, prompt, about)? {
        return Ok(false);
    }
    if !hand.is_empty() {
        discard::run_as_cost(run, hand, |run| discard::discard_batch(run, hand))?;
    }
    Ok(true)
}

/// How many cards `effect` has `player` discard, when it is a discard by that player.
pub(super) fn discards_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
) -> Result<Option<u8>, Full> {
    Ok(match *effect {
        Effect::Discard { player: who, count } if run.one(who) == Some(player) => {
            let count = discard::count_of(run, who, player, count)?;
            Some(u8::try_from(count).map_err(|_| Full::here())?)
        }
        Effect::Sequence(_)
        | Effect::RollDie(vellum_card::Roll { .. })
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
        | Effect::ForEachPlayer { .. }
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
        | Effect::RevealUntil { .. }
        | Effect::RevealUntilCounted { .. }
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
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore(_)
        | Effect::Discover { .. }
        | Effect::Keyword(_)
        | Effect::ManifestDread(_)
        | Effect::Manifest(_)
        | Effect::Amass { .. }
        | Effect::Subgame
        | Effect::FlipCoin(_)
        | Effect::Throw(_)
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
        | Effect::DealDamage { .. }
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
        | Effect::ForLinkedPlayer(_)
        | Effect::OwnersPut(_)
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
        | Effect::FirstWilling(..)
        | Effect::FirstToPay { .. }
        | Effect::CumulativeUpkeep
        | Effect::OnStack(_) => None,
    })
}
