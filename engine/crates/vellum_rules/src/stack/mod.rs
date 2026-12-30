//! The stack ([CR 405](https://yawgatog.com/resources/magic-rules/#R405)): what is known of a
//! spell on it, and a spell leaving it without resolving. A spell has the characteristics
//! of its associated card ([CR 405.4]): "Each spell has all the characteristics of the card
//! associated with it."
//!
//! Implements: CR 405
//!
//! [CR 405.4]: https://yawgatog.com/resources/magic-rules/#R4054

pub(crate) mod batch;
pub(crate) mod control;
pub mod delayed_triggers;
mod epic;
pub mod resolve;
pub(crate) mod retarget;
pub mod trigger;
mod x;

use crate::bitboard::Bitboard;
use crate::casting;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Reason;
use crate::state::{ObjectRef, StackEntry, Zone};
use crate::zones;

/// Takes the spells among `objects` off the stack, for an effect that moves their cards to
/// `to` without their resolving, and exiles those that are exiled instead
/// ([`crate::replacement::exiled_instead`]). Returns the objects still to move.
pub(crate) fn unstack<L: Layout>(
    game: &mut Game<'_, L>,
    objects: Bitboard<L::Slot>,
    to: Zone,
) -> Result<Bitboard<L::Slot>, Full> {
    if (objects & casting::spells(game.state)).is_empty() {
        return Ok(objects);
    }
    let flashback = remove_spells(game, objects, to)?;
    if !flashback.is_empty() {
        zones::move_all(game, flashback, Zone::Exile, Reason::Effect)?;
    }
    Ok(objects & !flashback)
}

/// Removes the spells in `objects` and returns the ones that go to exile instead, including
/// spells cast for their flashback cost (see [CR 702.34a]): "If the flashback cost was paid,
/// exile this card instead of putting it anywhere else any time it would leave the stack."
///
/// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
#[cold]
#[inline(never)]
fn remove_spells<L: Layout>(
    game: &mut Game<'_, L>,
    objects: Bitboard<L::Slot>,
    to: Zone,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut flashback = Bitboard::EMPTY;
    let mut spells: L::Queue<ObjectRef<L>, 128> = Default::default();
    // Removing a spell reports its current position on the stack. Visit from the top of
    // the stack down so unrelated slot numbers cannot change those events.
    for spell in game
        .state
        .stack()
        .iter()
        .rev()
        .filter_map(StackEntry::spell)
    {
        if objects.contains(spell.slot) {
            spells.push(spell)?;
        }
    }
    for &spell in spells.iter() {
        let slot = spell.slot;
        let Some(stack_spell) = game.state.spell(spell) else {
            continue;
        };
        let taken = (game.state)
            .take_off_stack(game.table, game.sink, stack_spell)?
            .is_some();
        if taken && crate::replacement::exiled_instead(game.state, stack_spell, to) {
            flashback.insert(slot);
        }
    }
    Ok(flashback)
}

/// The instructions about a spell on the stack that need no more than this to dispatch: rebound,
/// plotting it as it resolves, copying it with given targets, countering it to copy it, and clearing
/// the stack. None leaves the outcome as
/// it was.
#[cold]
#[inline(never)]
pub(crate) fn of_a_spell<L: crate::layout::Layout>(
    run: &mut crate::interpret::Run<'_, '_, L>,
    effect: vellum_card::StackEffect,
) -> Result<Option<crate::interpret::Outcome<L>>, crate::card::Stop> {
    use vellum_card::StackEffect;
    match effect {
        StackEffect::GainsRebound(spells) => crate::casting::gain_rebound(run, spells)?,
        StackEffect::PlotAsResolves(spells) => crate::casting::plot_as_resolves(run, spells)?,
        StackEffect::ExileAndReturnAtEndStep(spells) => {
            crate::casting::exile_and_return_as_resolves(run, spells)?;
        }
        StackEffect::ExileOnResolveWith(spells, kind) => {
            let how = crate::state::MoveReplacement::ExileWithCounterAsResolves(kind);
            crate::casting::exile_with_counters_as_resolves(run, spells, how)?;
        }
        StackEffect::SuspendAsResolves(spells, time) => {
            let how = crate::state::MoveReplacement::SuspendAsResolves(time);
            crate::casting::exile_with_counters_as_resolves(run, spells, how)?;
        }
        StackEffect::MayExileLinkedAsResolves(spells) => {
            crate::casting::offer_exile_as_resolves(run, spells)?;
        }
        StackEffect::CounterOpposingEntries => {
            return crate::actions::counter::opposing_instruction(run).map(Some);
        }
        StackEffect::CounterAbilities(players) => {
            return crate::actions::counter::abilities_instruction(run, players).map(Some);
        }
        StackEffect::DoubleX(spells) => return x::double_instruction(run, spells).map(Some),
        StackEffect::SetX { target, value } => {
            return x::set_instruction(run, target, value).map(Some);
        }
        StackEffect::CounterThenMayCopy { spell, condition } => {
            return crate::objects::copy::countered_instruction(run, spell, condition).map(Some);
        }
        StackEffect::CopyTargeting { of, to } => {
            let by = crate::objects::copy::CopiedBy::AbilityController;
            let to = crate::objects::copy::AimedAt::Permanents(to);
            return crate::objects::copy::targeting_instruction(run, of, to, by).map(Some);
        }
        StackEffect::CopyForEachLegal { of, among } => {
            let by = crate::objects::copy::CopiedBy::Caster;
            let to = crate::objects::copy::AimedAt::Permanents(*among);
            return crate::objects::copy::targeting_instruction(run, of, to, by).map(Some);
        }
        StackEffect::CopyForEachPermanentOrPlayer(of) => {
            let by = crate::objects::copy::CopiedBy::AbilityController;
            let to = crate::objects::copy::AimedAt::EveryOther;
            return crate::objects::copy::targeting_instruction(run, of, to, by).map(Some);
        }
        StackEffect::CopyControlledExceptSelf => {
            return crate::objects::copy::controlled_instruction(run).map(Some);
        }
        StackEffect::CounterToLibraryEnd(spells) => {
            return crate::actions::counter::to_library_end_instruction(run, spells).map(Some);
        }
        StackEffect::CounterToLibraryBottom(spells) => {
            return crate::actions::counter::to_library_bottom_instruction(run, spells).map(Some);
        }
        StackEffect::CounterOntoBattlefield(spells, types) => {
            return crate::actions::counter::onto_battlefield_instruction(run, spells, types)
                .map(Some);
        }
        StackEffect::CopyForPaidTargets(cost) => {
            let by = crate::objects::copy::CopiedBy::AbilityController;
            let to = crate::objects::copy::AimedAt::Paid(cost);
            let of = vellum_card::Objects::TriggeredOn;
            return crate::objects::copy::targeting_instruction(run, of, to, by).map(Some);
        }
        StackEffect::CopyForOtherOpponents => {
            let by = crate::objects::copy::CopiedBy::AbilityController;
            let to = crate::objects::copy::AimedAt::OtherOpponents;
            let of = vellum_card::Objects::TriggeredOn;
            return crate::objects::copy::targeting_instruction(run, of, to, by).map(Some);
        }
        StackEffect::ExileRemembered { spell, kind, count } => {
            return crate::objects::remembered::exile_instruction(run, spell, kind, *count)
                .map(Some)
                .map_err(Into::into);
        }
        StackEffect::PutRemembered { card, player } => {
            return crate::objects::remembered::put_instruction(run, card, player)
                .map(Some)
                .map_err(Into::into);
        }
        StackEffect::ExileOtherSpellsAndCounterAbilities => {
            crate::actions::counter::dismiss_instruction(run)?;
        }
        StackEffect::RetargetAnyOthers => retarget::any_others_instruction(run)?,
        StackEffect::RetargetByGreatestReveal { of, silent } => {
            retarget::by_greatest_reveal(run, of, silent)?;
        }
        StackEffect::CounterOpponentsUnlessPaid(mana) => {
            crate::casting::payment::counter_unless_paid(run, mana)?;
        }
        StackEffect::Ward | StackEffect::ChangeTargets { .. } | StackEffect::GainControl { .. } => {
            unreachable!("dispatched by the interpreter")
        }
    }
    Ok(None)
}
