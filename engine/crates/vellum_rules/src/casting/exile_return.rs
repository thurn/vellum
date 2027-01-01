//! A spell that an effect has exiled as it resolves and whose card then returns to its owner's
//! hand at the beginning of the next end step ([`StackEffect::ExileAndReturnAtEndStep`]).
//!
//! Implements: none. The replacement module declares the rules of replacement effects (CR 614.1a).
//!
//! [`StackEffect::ExileAndReturnAtEndStep`]: vellum_card::StackEffect::ExileAndReturnAtEndStep

use vellum_card::Objects;
use vellum_kernel::memos::{Link, Memo};
use vellum_kernel::reference::Spell;

use crate::card::Flow;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Reason, Sink};
use crate::state::{
    AbilityRef, Continuous, Duration, MoveReplacement, StackEntry, State, TriggeredAbility, Zone,
};
use crate::table::GameTable;

use super::{leave_stack, plotted_spell};

/// Marks each of `spells` still on the stack to be exiled as it resolves and returned later
/// (see [CR 614.1a]): "Effects that use the word “instead” are replacement effects." It replaces
/// only a move into the graveyard of the ability's controller, so a spell another player owns is
/// left alone. A spell marked already gains nothing.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
pub(crate) fn exile_and_return_as_resolves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: Objects,
) -> Flow {
    run.carry_out_or_nothing(None)?;
    let spells = run.scene().objects(spells);
    let source = run.resolution().entry.card();
    let you = run.resolution().entry.controller();
    for &slot in run.in_game_order(spells)?.iter() {
        let spell = run.state().object_ref(slot);
        if run.state().spell_stack_position(slot).is_none()
            || run.state().object(slot).owner() != Some(you)
            || run.state().returns_as_resolves(spell).is_some()
        {
            continue;
        }
        let mark = Continuous::Move(spell, MoveReplacement::ExileAndReturnAtEndStep);
        run.game()
            .state
            .start_effect(source, mark, Duration::Indefinite)?;
        if let Some(origin) = run.resolution().entry.object() {
            run.game()
                .state
                .remember(slot, Memo::ReturnSource(Link::to(origin)))?;
        }
        run.count_as_done();
    }
    Ok(())
}

/// Whether the resolved spell `spell` is exiled to be returned: an effect says so, and with
/// another replacement of where it goes (`another`, a plot mark, a flashback cost or a like
/// effect), its controller chooses this one (see CR 616.1).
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
    let Some(source) = s.returns_as_resolves(spell.into()) else {
        return Ok(false);
    };
    let another = another
        || crate::replacement::replaces_graveyard_from_stack(s, t, spell.slot())
        || s.plots_as_resolves(spell.into()).is_some()
        || s.exiled_with_counters_as_resolves(spell.into())
            .next()
            .is_some()
        || s.move_replacements(spell.into()).any(|r| {
            matches!(
                r,
                MoveReplacement::ExileInsteadOfGraveyard
                    | MoveReplacement::BottomInsteadOfGraveyard
                    | MoveReplacement::Flashback
                    | MoveReplacement::ExileInsteadOfLeaving
            )
        });
    if !another {
        return Ok(true);
    }
    plotted_spell::chosen(s, t, sink, entry, spell, Some(source))
}

/// Exiles the resolved spell and, if its card went to exile, creates the delayed ability that
/// returns it (see CR 603.7). It carries the card the spell became there, so a card that has left
/// exile by then stays where it is (see CR 400.7). A copy is no card and is only exiled.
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
    // See CR 603.7e: "the source of that delayed triggered ability is the
    // same as the source of that other ability." The mark required the owner
    // to control that ability. Taking the spell cannot change who created it.
    let controller = s.object(slot).owner();
    let card = s
        .returns_as_resolves(spell.into())
        .expect("the replacement was chosen");
    let source = s.return_source(slot);
    let copy = s.object(slot).is_token();
    leave_stack(s, t, sink, entry, Zone::Exile, Reason::Resolve)?;
    if copy || s.object(slot).zone() != Zone::Exile {
        return Ok(());
    }
    let of = AbilityRef {
        source,
        card,
        face: vellum_card::FaceIx::FRONT,
        ability: TriggeredAbility::exiled_spell_return(),
        controller: controller.expect("only an owned spell is marked").into(),
    };
    s.delay_trigger(
        sink,
        of,
        L::Count::default(),
        crate::bitboard::Bitboard::single(slot),
        None,
    )
}
