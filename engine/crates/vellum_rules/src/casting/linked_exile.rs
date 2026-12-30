//! A spell that an effect has exiled as it resolves, linked to the object whose ability says so
//! ([`KeywordEffect::ExileOnResolve`]).
//!
//! Implements: none. The replacement module declares the rules of replacement effects (CR 614.1a).
//!
//! [`KeywordEffect::ExileOnResolve`]: vellum_card::KeywordEffect::ExileOnResolve

use vellum_card::{Objects, Prompt, Purpose};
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

/// Marks each of `spells` still on the stack to be exiled as it resolves and linked to the object
/// whose ability is resolving (see [CR 614.1a]): "Effects that use the word “instead” are
/// replacement effects." A spell that object has marked already gains nothing. An ability with no
/// source has nothing to link the spell to and does nothing.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
pub(crate) fn exile_linked_as_resolves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
) -> Flow {
    run.carry_out_or_nothing(None)?;
    let Some(source) = run.resolution().needed_source() else {
        return Ok(());
    };
    let spells = run.scene().objects(spells);
    for &slot in run.in_game_order(spells)?.iter() {
        if run.state().spell_stack_position(slot).is_none()
            || (run.state().exilers_as_resolves(slot)).any(|marked| marked == source)
        {
            continue;
        }
        let mark = Memo::ExilesAsResolves(Link::to(source));
        run.game().state.remember(slot, mark)?;
        run.count_as_done();
    }
    Ok(())
}

/// Exiles the resolved spell `spell` linked to the object whose effect says so, and says whether it
/// did. With another replacement of where it goes (`another`, its own card's or that of any other
/// effect), or the effects of several objects, its controller chooses one (see CR 616.1).
#[cold]
#[inline(never)]
pub(super) fn exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    another: bool,
) -> Result<bool, Full> {
    let slot = spell.slot();
    if s.exilers_as_resolves(slot).next().is_none() {
        return Ok(false);
    }
    let marked = spell.into();
    let another = another
        || s.returns_as_resolves(marked).is_some()
        || s.exiled_with_counters_as_resolves(marked).next().is_some()
        || s.plots_as_resolves(marked).is_some()
        || s.to_hand_as_resolves(marked).is_some()
        || crate::replacement::redirects_resolved_spell(s, t, sink, spell)?;
    let Some(source) = chosen(s, sink, entry, slot, another)? else {
        return Ok(false);
    };
    leave_stack(s, t, sink, entry, Zone::Exile, Reason::Resolve)?;
    linked::link_exiled(
        &mut Game::new(s, t, sink),
        Bitboard::single(slot),
        source,
        None,
    )?;
    Ok(true)
}

/// The object whose effect exiles the spell in `slot`, or none if its controller chooses
/// `another` replacement instead, which is offered as the spell. Only a choice between two or more
/// is asked.
fn chosen<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    slot: L::Slot,
    another: bool,
) -> Result<Option<ObjectRef<L>>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let mut sources: L::Queue<Option<ObjectRef<L>>, OPTIONS> = Default::default();
    if another {
        options.push(Opt::Object(slot))?;
        sources.push(None)?;
    }
    // An object that has left is shown as its card in the public zone it went to. Where there is
    // none to show, or a new object that is offered itself is in its place, the answer is `Done`.
    // Nothing on the battlefield tells several such objects apart, so the first stands for all.
    for current in [true, false] {
        for source in s.exilers_as_resolves(slot) {
            if s.is_current(source) != current {
                continue;
            }
            let shown = Opt::Object(source.slot);
            let option = if current
                || (s.object(source.slot).zone().is_public()
                    && !options.as_slice().contains(&shown))
            {
                shown
            } else {
                Opt::Done
            };
            if !options.as_slice().contains(&option) {
                options.push(option)?;
                sources.push(Some(source))?;
            }
        }
    }
    if sources.len() == 1 {
        return Ok(sources.as_slice()[0]);
    }
    let decision = Decision::options(
        entry.controller(),
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    let answer = crate::replacement::answer(s, sink, &decision)?;
    Ok(answer
        .as_index()
        .and_then(|at| sources.as_slice().get(at).copied())
        .flatten())
}
