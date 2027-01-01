//! A spell that an effect has exiled as it resolves and that then becomes plotted
//! ([`StackEffect::PlotAsResolves`]).
//!
//! Implements: none. The replacement module declares the rules of replacement effects (CR 614.1a).
//!
//! [`StackEffect::PlotAsResolves`]: vellum_card::StackEffect::PlotAsResolves

use vellum_card::{Objects, Prompt, Purpose};
use vellum_kernel::reference::Spell;

use crate::card::Flow;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Reason, Sink};
use crate::state::{Continuous, Duration, MoveReplacement, StackEntry, State, Zone};
use crate::table::GameTable;

use super::{leave_stack, permit};

/// Marks each of `spells` still on the stack to be exiled as it resolves and become plotted
/// (see [CR 614.1a]): "Effects that use the word “instead” are replacement effects." A spell
/// marked already gains nothing, since it can be plotted only once.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
pub(crate) fn plot_as_resolves<L: Layout>(run: &mut Run<'_, '_, L>, spells: Objects) -> Flow {
    run.carry_out_or_nothing(None)?;
    let spells = run.scene().objects(spells);
    let source = run.resolution().entry.card();
    for &slot in run.in_game_order(spells)?.iter() {
        let spell = run.state().object_ref(slot);
        if run.state().spell_stack_position(slot).is_none()
            || run.state().plots_as_resolves(spell).is_some()
        {
            continue;
        }
        let mark = Continuous::Move(spell, MoveReplacement::PlotAsResolves);
        run.game()
            .state
            .start_effect(source, mark, Duration::Indefinite)?;
        run.count_as_done();
    }
    Ok(())
}

/// Whether the resolved spell `spell` is exiled and becomes plotted: an effect says so, and with
/// `another` replacement of where it goes (its buyback, its rebound, its Adventure or its Omen),
/// its controller chooses that one (see [CR 616.1]): "If two or more replacement and/or
/// prevention effects are attempting to modify the way an event affects an object or player, the
/// affected object’s controller (or its owner if it has no controller) or the affected player
/// chooses one to apply". The question offers the spell, for its own replacement, and the
/// permanent whose effect plots it.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
#[cold]
#[inline(never)]
pub(super) fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    another: bool,
) -> Result<bool, Full> {
    let Some(source) = s.plots_as_resolves(spell.into()) else {
        return Ok(false);
    };
    if !another {
        return Ok(true);
    }
    chosen(s, t, sink, entry, spell, Some(source))
}

/// Asks the spell's controller which replacement applies: the other one, offered as the spell,
/// or that of the effect of `source`, offered as that card (see CR 616.1). Whether it is the
/// latter. With no `source`, as for an effect that no card is known for, the latter is offered as
/// `Done`.
#[cold]
#[inline(never)]
pub(super) fn chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    source: Option<L::Card>,
) -> Result<bool, Full> {
    // Of several permanents of that card, the one the spell's controller controls is shown. It may
    // have left since: its card is then shown in the public zone it is in. With no card to show,
    // the other answer is `Done`: the spell's own replacement doesn't apply.
    let shown = [
        Zone::Battlefield,
        Zone::Graveyard,
        Zone::Exile,
        Zone::Command,
    ]
    .into_iter()
    .find_map(|zone| {
        let of_source = s
            .in_zone(zone)
            .filter(|slot| Some(s.definition(slot).record(t).0) == source && slot != spell.slot());
        of_source
            .min(|slot| {
                let others = s.controller_or_owner(slot) != Some(entry.controller());
                (others, slot)
            })
            .map(|(_, slot)| slot)
    })
    .map_or(Opt::Done, Opt::Object);
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    options.push(Opt::Object(spell.slot()))?;
    options.push(shown)?;
    let decision = Decision::options(
        entry.controller(),
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    let chosen = crate::replacement::answer(s, sink, &decision)?;
    Ok(chosen.as_index() == Some(1))
}

/// Exiles the resolved spell and has its card become plotted if it was exiled: another
/// replacement effect may have put it elsewhere. Its owner may cast it, whoever cast the spell. A
/// copy is no card and is only exiled.
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
) -> Result<(), Full> {
    let slot = spell.slot();
    let source = s
        .plots_as_resolves(spell.into())
        .expect("a spell marked to be plotted");
    let copy = s.object(slot).is_token();
    leave_stack(s, t, sink, entry, Zone::Exile, Reason::Resolve)?;
    if copy {
        return Ok(());
    }
    let (card, owner) = (s.object_ref(slot), s.object(slot).owner());
    let player = owner.unwrap_or(entry.controller());
    permit::plot(&mut Game::new(s, t, sink), source, card, player)
}
