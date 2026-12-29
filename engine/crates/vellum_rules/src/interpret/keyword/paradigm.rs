//! Paradigm ([CR 702.192a]): observing successful spell resolutions, exiling resolving paradigm
//! spells, and installing one recurring delayed triggered ability per qualifying controller and
//! spell name.
//!
//! Implements: CR 702.192a
//!
//! [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
//! [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
//! [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
//! [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a

use vellum_card::{Ability, AbilityIx};
use vellum_kernel::Number as _;
use vellum_kernel::copiable::Copiable;

use crate::actions::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::stack::delayed_triggers;
use crate::state::Zone;

/// [`KeywordEffect::Paradigm`](vellum_card::KeywordEffect::Paradigm) ([CR 702.192a]): exiles the
/// resolving spell and, if this is the first time its controller has resolved a spell with this
/// name this game, installs one recurring delayed triggered ability for each of their first main
/// phases.
///
/// [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let copiable = resolution
        .entry
        .spell()
        .and_then(|spell| game.state.spell(spell))
        .map(|spell| game.state.copiable(spell.slot()));
    let exiled = apply(game, resolution, copiable)?;
    Ok(run.now_exiled(exiled)?)
}

/// Captures a resolving spell's copiable values before its instructions run, gated on
/// [`Capability::Paradigm`].
#[inline]
pub(crate) fn copiable<L: Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    spell: Option<crate::state::ObjectRef<L>>,
) -> Option<Copiable<L>> {
    if !t.can(crate::table::Capability::Paradigm) {
        return None;
    }
    spell
        .and_then(|sp| s.spell(sp))
        .map(|sp| s.copiable(sp.slot()))
}

/// Records a resolving spell's name for paradigm when `copiable` was captured.
#[inline]
pub(crate) fn note_resolved<L: Layout>(
    s: &mut crate::state::State<L>,
    t: &crate::table::GameTable,
    controller: crate::ids::Seat,
    copiable: Option<Copiable<L>>,
) -> Result<(), Full> {
    if let Some(values) = copiable {
        let _ = s.note_spell_resolved(t, controller, values)?;
    }
    Ok(())
}

/// Observes a successfully resolved instant or sorcery spell in a game with paradigm, and runs
/// paradigm's final spell instruction when the resolving face has [`Ability::paradigm`].
///
/// `copiable` is captured before the spell's own instructions run so the characteristics remain
/// available even if an earlier instruction moved the spell off the stack.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the resolving spell"
)]
pub(crate) fn after_spell<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    copiable: Option<Copiable<L>>,
) -> Result<(), Full> {
    if resolution.entry.spell().is_none() {
        return Ok(());
    }
    let _ = apply(game, resolution, copiable)?;
    Ok(())
}

/// Records the controller's first resolution of `copiable`'s name; if the resolving face has
/// [`Ability::paradigm`], exiles the spell (even on later resolutions) and installs the recurring
/// delayed trigger on the first resolution only.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the resolving spell"
)]
fn apply<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    copiable: Option<Copiable<L>>,
) -> Result<Bitboard<L::Slot>, Full> {
    let entry = &resolution.entry;
    let controller = entry.controller();
    // Check whether this is the first resolution before recording and before exiling.
    let ordinal = match copiable {
        Some(values) => game
            .state
            .note_spell_resolved(game.table, controller, values)?,
        None => None,
    };
    let face = game.table.def(entry.card()).face(entry.face());
    let Some(index) = face.abilities.iter().position(Ability::is_paradigm) else {
        return Ok(Bitboard::EMPTY);
    };
    let mut exiled = Bitboard::EMPTY;
    if let Some(spell) = entry.spell().filter(|&sp| game.state.is_current(sp)) {
        let cards = Bitboard::single(spell.slot);
        exile::exile(game, controller, cards)?;
        exiled = cards & game.state.in_zone(Zone::Exile);
    }
    if let Some(ordinal) = ordinal {
        let ability =
            AbilityIx::new(u8::try_from(index).expect("a face has fewer than 256 abilities"));
        let of = delayed_triggers::source(resolution, ability);
        let amount = i64::try_from(ordinal)
            .ok()
            .and_then(L::Count::try_from_i64)
            .ok_or_else(Full::here)?;
        // Carrying no object reference keeps the delayed trigger intact even if the exiled card
        // later leaves exile (see CR 603.7b; CR 702.192a).
        game.state
            .delay_trigger(game.sink, of, amount, Bitboard::EMPTY, None)?;
    }
    Ok(exiled)
}
