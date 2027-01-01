//! A spell that an effect has exiled with counters on it as it resolves
//! ([`StackEffect::ExileOnResolveWith`]), which may give its card suspend
//! ([`StackEffect::SuspendAsResolves`]).
//!
//! Implements: none. The replacement module declares the rules of replacement effects (CR 614.1a).
//!
//! [`StackEffect::ExileOnResolveWith`]: vellum_card::StackEffect::ExileOnResolveWith
//! [`StackEffect::SuspendAsResolves`]: vellum_card::StackEffect::SuspendAsResolves

use vellum_card::{CounterKind, Objects};
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::interpret::keyword::gain_suspend;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Reason, Sink};
use crate::state::{Continuous, Duration, MoveReplacement, StackEntry, State, Zone};
use crate::table::GameTable;

use super::plotted_spell;

/// Marks each of `spells` still on the stack to be exiled with counters as `replacement` says as it resolves
/// (see [CR 614.1a]): "Effects that use the word “instead” are replacement effects." It replaces
/// only a move into the graveyard of the ability's controller, so a spell another player owns is
/// left alone. A spell marked with the same replacement already gains nothing: once one of the effects has
/// exiled it, no other applies.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
pub(crate) fn exile_with_counters_as_resolves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
    replacement: MoveReplacement,
) -> Flow {
    run.carry_out_or_nothing(None)?;
    let spells = run.scene().objects(spells);
    let source = run.resolution().entry.card();
    let you = run.resolution().entry.controller();
    for &slot in run.in_game_order(spells)?.iter() {
        let spell = run.state().object_ref(slot);
        if run.state().spell_stack_position(slot).is_none()
            || run.state().object(slot).owner() != Some(you)
            || run
                .state()
                .move_replacements(spell)
                .any(|r| r == replacement)
        {
            continue;
        }
        let mark = Continuous::Move(spell, replacement);
        run.game()
            .state
            .start_effect(source, mark, Duration::Indefinite)?;
        run.count_as_done();
    }
    Ok(())
}

/// How the resolved spell `spell` is exiled with counters on it, if an effect says so. With another
/// replacement of where it goes (`another`, a plot mark, its own card's or an effect that sends cards
/// bound for a graveyard elsewhere), or two effects that exile it with different counters, its
/// controller chooses one (see CR 616.1).
#[cold]
#[inline(never)]
pub(super) fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    another: bool,
) -> Result<Option<MoveReplacement>, Full> {
    let mut left = s.exiled_with_counters_as_resolves(spell.into()).count();
    if left == 0 {
        return Ok(None);
    }
    let another = another
        || s.plots_as_resolves(spell.into()).is_some()
        || crate::replacement::redirects_resolved_spell(s, t, sink, spell)?;
    for (source, how) in s.exiled_with_counters_as_resolves(spell.into()) {
        left -= 1;
        // The last of them applies unasked where nothing else does.
        if (!another && left == 0) || plotted_spell::chosen(s, t, sink, entry, spell, Some(source))?
        {
            return Ok(Some(how));
        }
    }
    Ok(None)
}

/// Exiles the resolved spell with counters on it as `how` says. The counters belong to the new
/// object in exile, so they are part of the move. A card exiled with time counters then gains
/// suspend unless it has it, and one that a replacement effect put elsewhere does not.
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    spell: Spell<L>,
    how: MoveReplacement,
) -> Result<(), Full> {
    let (kind, count) = if let MoveReplacement::ExileWithCounterAsResolves(kind) = how {
        (kind, 1)
    } else if let MoveReplacement::SuspendAsResolves(time) = how {
        (CounterKind::Time, time)
    } else {
        unreachable!("a replacement that exiles a spell with counters")
    };
    let with_counters = Entry {
        counters: Some((kind, count.into())),
        ..Entry::default()
    };
    let slot = Bitboard::single(spell.slot());
    event::move_batch(
        s,
        t,
        sink,
        slot,
        Zone::Exile,
        Reason::Resolve,
        with_counters,
    )?;
    if matches!(how, MoveReplacement::SuspendAsResolves(_)) {
        gain_suspend(s, t, spell.slot())?;
    }
    Ok(())
}
