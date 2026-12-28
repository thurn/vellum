//! A spell that an effect has exiled with a counter on it as it resolves
//! ([`StackEffect::ExileOnResolveWith`]).
//!
//! Implements: none. The replacement module declares the rules of replacement effects (CR 614.1a).
//!
//! [`StackEffect::ExileOnResolveWith`]: vellum_card::StackEffect::ExileOnResolveWith

use vellum_card::{CounterKind, Objects};
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Reason, Sink};
use crate::state::{Continuous, Duration, MoveReplacement, StackEntry, State, Zone};
use crate::table::GameTable;

use super::plotted_spell;

/// Marks each of `spells` still on the stack to be exiled with a `kind` counter as it resolves
/// (see [CR 614.1a]): "Effects that use the word “instead” are replacement effects." It replaces
/// only a move into the graveyard of the ability's controller, so a spell another player owns is
/// left alone. A spell marked with that kind already gains nothing: once one of the effects has
/// exiled it, no other applies.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
pub(crate) fn exile_with_counter_as_resolves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
    kind: CounterKind,
) -> Flow {
    run.carry_out_or_nothing(None)?;
    let spells = run.scene().objects(spells);
    let source = run.resolution().entry.card();
    let you = run.resolution().entry.controller();
    let replacement = MoveReplacement::ExileWithCounterAsResolves(kind);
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

/// The counter the resolved spell `spell` is exiled with, if an effect says so. With another
/// replacement of where it goes (`another`, a plot mark, its own card's or an effect that sends cards
/// bound for a graveyard elsewhere), its controller chooses this one (see CR 616.1).
#[cold]
#[inline(never)]
pub(super) fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    another: bool,
) -> Result<Option<CounterKind>, Full> {
    let Some((source, kind)) = s.exiled_with_counter_as_resolves(spell.into()) else {
        return Ok(None);
    };
    let another = another
        || s.plots_as_resolves(spell.into()).is_some()
        || crate::replacement::redirects_resolved_spell(s, t, sink, spell)?;
    let chosen = !another || plotted_spell::chosen(s, t, sink, entry, spell, source)?;
    Ok(chosen.then_some(kind))
}

/// Exiles the resolved spell with a `kind` counter on it. The counter belongs to the new object in
/// exile, so it is part of the move.
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    spell: Spell<L>,
    kind: CounterKind,
) -> Result<(), Full> {
    let with_counter = Entry {
        counters: Some((kind, 1_u8.into())),
        ..Entry::default()
    };
    let slot = Bitboard::single(spell.slot());
    event::move_batch(s, t, sink, slot, Zone::Exile, Reason::Resolve, with_counter)
}
