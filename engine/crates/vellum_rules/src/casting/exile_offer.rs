//! A spell that an effect lets a player exile as it resolves, linked to the effect's source
//! ([`StackEffect::MayExileLinkedAsResolves`]).
//!
//! Implements: none. The replacement module declares the rules of replacement effects (CR 614.1a),
//! and the linked module those of linked abilities (CR 607.2a).
//!
//! [`StackEffect::MayExileLinkedAsResolves`]: vellum_card::StackEffect::MayExileLinkedAsResolves

use vellum_card::{Objects, Place, Prompt, Purpose};
use vellum_kernel::memos::{Link, Memo};
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::objects::linked;
use crate::replacement::event::{Reason, Sink};
use crate::state::{ObjectRef, StackEntry, State, Zone};
use crate::table::GameTable;

use super::leave_stack;

/// Lets the ability's controller exile each of `spells` still on the stack as it resolves (see
/// [CR 614.1a]): "Effects that use the word “instead” are replacement effects." The spell remembers
/// the ability's source, to be linked to it. A second such effect of one source offers nothing
/// more, while one of another source is an exile of its own. It doesn't matter who owns the spell.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
pub(crate) fn offer_exile_as_resolves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
) -> Flow {
    run.carry_out_or_nothing(None)?;
    let spells = run.scene().objects(spells);
    let entry = &run.resolution().entry;
    let (you, source) = (entry.controller(), entry.object());
    for &slot in run.in_game_order(spells)?.iter() {
        let spell = run.state().object_ref(slot);
        if run.state().spell_stack_position(slot).is_none() {
            continue;
        }
        if run.state().exile_offered_to(spell).is_none() {
            let offer = Memo::ExileOfferedTo(you);
            run.game().state.remember(slot, offer)?;
        }
        if let Some(source) = source
            && !run.state().exile_offered_by(slot).any(|by| by == source)
        {
            let memo = Memo::ExileOfferedBy(Link::to(source));
            run.game().state.remember(slot, memo)?;
        }
        run.count_as_done();
    }
    Ok(())
}

/// The object that a spell a player chose to exile is exiled with, or none where the effect had no
/// source by the time it began.
#[derive(Clone, Copy)]
pub(super) struct Exiler<L: Layout>(Option<ObjectRef<L>>);

/// Asks the player whom an effect lets exile the resolved spell `spell` whether they do, and
/// returns the object it is then exiled with, or `None` if they don't. With
/// several objects still there that offer it, the player picks one of them. An object that has left
/// makes no difference beside one that is still there, since nothing can refer to its cards any
/// more.
#[inline]
pub(super) fn accepted<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    spell: Spell<L>,
) -> Result<Option<Exiler<L>>, Full> {
    let Some(player) = s.exile_offered_to(spell.into()) else {
        return Ok(None);
    };
    let slot = spell.slot();
    let about = Bitboard::single(slot);
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let present = |by: &ObjectRef<L>| s.is_current(*by);
    if s.exile_offered_by(slot).filter(present).count() > 1 {
        // First, so that a run that can't stop to ask declines.
        options.push(Opt::Done)?;
        for by in s.exile_offered_by(slot).filter(present) {
            options.push(Opt::Object(by.slot))?;
        }
        let prompt = Prompt::new(Purpose::Replace);
        let question =
            Decision::options(player, DecisionKind::ChooseUpTo, options, prompt).about(about);
        let answer = crate::replacement::answer(s, sink, &question)?;
        let Some(Opt::Object(by)) = question.candidates.option(answer) else {
            return Ok(None);
        };
        return Ok(Some(Exiler(Some(s.object_ref(by)))));
    }
    options.push(Opt::No)?;
    options.push(Opt::Yes)?;
    let prompt = Prompt::new(Purpose::Move).places(Place::Exile, Place::Graveyard);
    let question = Decision::options(player, DecisionKind::YesNo, options, prompt).about(about);
    let answer = crate::replacement::answer(s, sink, &question)?;
    if question.candidates.option(answer) != Some(Opt::Yes) {
        return Ok(None);
    }
    let by = (s.exile_offered_by(slot).find(present)).or_else(|| s.exile_offered_by(slot).next());
    Ok(Some(Exiler(by)))
}

/// Exiles the resolved spell, and links its card to `exiler` (see [CR 607.2a]): "The second ability
/// refers only to cards in the exile zone that were put there as a result of an instruction to
/// exile them in the first ability." A copy is no card and is only exiled.
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    exiler: Exiler<L>,
) -> Result<(), Full> {
    let slot = Bitboard::single(spell.slot());
    leave_stack(s, t, sink, entry, Zone::Exile, Reason::Resolve)?;
    match exiler.0 {
        Some(exiler) => linked::link_exiled(&mut Game::new(s, t, sink), slot, exiler),
        None => Ok(()),
    }
}
