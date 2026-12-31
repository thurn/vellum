//! A spell exiled with the choices made for it, and put back onto the stack later as a copy of
//! itself: [`StackEffect::ExileRemembered`] and [`StackEffect::PutRemembered`].
//!
//! Implements: none. The parent module's copies of spells are CR 707.10, and CR 701.13 is exiling.
//!
//! [`StackEffect::ExileRemembered`]: vellum_card::StackEffect::ExileRemembered
//! [`StackEffect::PutRemembered`]: vellum_card::StackEffect::PutRemembered

use vellum_card::{Amount, CounterKind, Objects, Players};

use crate::bitboard::Bitboard;
use crate::casting;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::{self, Entry, EventKind, Reason};
use crate::state::Zone;
use crate::table::Capability;

/// "[Spell]'s controller exiles it with [count] [kind] counters on it", remembering the choices
/// made for it ([`crate::State::keep_exiled_spell`]). The counters are on it as it arrives. The
/// spell is not countered, so one that can't be countered is exiled too. A copy of a spell has no
/// card, so it ceases to exist in exile and nothing is remembered (see CR 111.6 and see CR 704.5e). The
/// outcome is the card, if it is in exile.
#[cold]
#[inline(never)]
pub(crate) fn exile_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spell: Objects,
    kind: CounterKind,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let count = run.scene().amount(count)?;
    let named = run.to_exile(spell);
    let Some(slot) = run.state().each_token(named).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(spell) = run.state().spell(run.state().object_ref(slot)) else {
        return Ok(Outcome::NOTHING);
    };
    run.remember(named)?;
    let game = run.game();
    let spell = crate::actions::counter::one_copy(game, spell)?;
    let slot = spell.slot();
    let copy = game.state.object(slot).is_token();
    let Some(remembered) = game.state.spell_to_remember(spell) else {
        return Ok(Outcome::NOTHING);
    };
    let controller = remembered.entry.controller();
    casting::unstack(game.state, game.table, game.sink, spell, Zone::Exile)?;
    let exiled = Bitboard::single(slot);
    let with_counters = Entry {
        counters: (!copy).then_some((kind, count)),
        ..Entry::default()
    };
    let (s, t) = (&mut *game.state, game.table);
    event::move_batch_by(
        s,
        t,
        game.sink,
        controller,
        exiled,
        Zone::Exile,
        Reason::Exile,
        with_counters,
    )?;
    if copy || s.object(slot).zone() != Zone::Exile {
        return Ok(Outcome::NOTHING);
    }
    if t.can(Capability::ReadsWhoExiled) {
        s.note_who_exiled(exiled, controller)?;
    }
    s.keep_exiled_spell(s.object_ref(slot), remembered)?;
    run.keep_exiled(exiled);
    Ok(run.now_in(exiled, Zone::Exile))
}

/// "[Player] puts [card] onto the stack as a copy of the original spell", of a card that
/// [`exile_instruction`] exiled. The card itself becomes the spell, controlled by that player, with
/// the original's modes, targets, division, X and costs paid (see [CR 707.10]): "a copy of a spell
/// isn't cast". So nothing that triggers on a
/// cast does, no cost is paid and no new target is chosen. What it targets is checked as it resolves
/// (see CR 608.2b). It is not the instruction to copy a spell, so nothing that triggers on copying
/// one does. Nothing happens if the card has left exile.
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[cold]
#[inline(never)]
pub(crate) fn put_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card: Objects,
    player: Players,
) -> Result<Outcome<L>, Full> {
    let scene = run.scene();
    let (Some(slot), Some(player)) = (
        run.state().each_token(scene.objects(card)).sole(),
        scene.players(player).sole(),
    ) else {
        return Ok(Outcome::NOTHING);
    };
    let game = run.game();
    let (s, t) = (&mut *game.state, game.table);
    let card = s.object_ref(slot);
    let Some(remembered) = s.exiled_spell(card) else {
        return Ok(Outcome::NOTHING);
    };
    event::move_one(s, t, game.sink, slot, Zone::Stack, Reason::Effect)?;
    let (entry, shares) = s.become_remembered_spell(t, card, player, remembered)?;
    s.put_on_stack(game.sink, entry)?;
    s.keep_stack_shares(shares)?;
    // See CR 707.10c: "the copy is put onto the stack with those targets."
    if t.listens_anywhere().hears(EventKind::Targeted) {
        casting::top_targeted(s, t)?;
    }
    Ok(run.now_in(Bitboard::single(slot), Zone::Stack))
}
