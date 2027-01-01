//! [`ChoiceEffect::CopyLandsOfChosenType`]: choose a nonbasic land type, freeze each land you
//! control of that type, make them copies of the model until end of turn, and give them haste
//! until end of turn.
//!
//! Implements: none. Combines catalog choice, copy effects, and keyword grants.

use vellum_card::{ChosenKind, Keywords, Objects, Types};
use vellum_kernel::effects::LayerChange;
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::interpret::choices;
use crate::interpret::run::Run;
use crate::interpret::{Outcome, Stop};
use crate::layout::Layout;
use crate::state::Duration;
use crate::table::Capability;

/// Resolves "Choose a nonbasic land type. Each land you control of that type becomes a copy of
/// [model] until end of turn and gains haste until end of turn."
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    model: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut originals = run.permanents(model);
    let Some(original) = run.state().next_permanent(&mut originals) else {
        return Ok(Outcome::NOTHING);
    };
    let model_slot = original.slot();
    let controller = run.resolution().entry.controller();
    let source = run.resolution().entry.card();

    let (game, resolution) = run.resolving();
    let chosen = choices::catalog(
        game,
        resolution,
        controller,
        ChosenKind::NonbasicLandType,
        Bitboard::single(model_slot),
    )?;

    // Announce the choice even if no lands match (see CR 608.2d): "the player announces
    // these while applying the effect."
    game.sink.note(Event::ValueChosen {
        player: controller,
        value: chosen,
    });

    // Snapshot the model's copiable values and freeze the matching lands before any land
    // becomes a copy (see CR 613.1a, see CR 707.2), even if the model is one of those lands.
    let table = run.game().table;
    let values = run.state().copiable_to_copy(model_slot).recorded(table);
    let own = run.state().inherited(table, model_slot);
    let kept = crate::zones::tokens::inherited(table, values, own);

    let mut lands = Bitboard::EMPTY;
    for &slot in run.state().battlefield() {
        if !run.state().object(slot).is_phased_out()
            && run.state().controller(slot) == controller
            && run.state().types(table, slot).contains(Types::LAND)
            && chosen.is_of(
                table,
                run.state().types(table, slot),
                run.state().colors(table, slot),
                run.state().derived(slot).subtypes,
            )
        {
            lands.insert(slot);
        }
    }
    if lands.is_empty() {
        return Ok(Outcome::NOTHING);
    }

    let mut remaining = run.state().permanents_in(lands);
    while let Some(copy) = run.state().next_permanent(&mut remaining) {
        let game = run.game();
        game.state
            .become_copy(game.table, source, copy, values, Duration::EndOfTurn)?;
        game.state.inherit(game.table, copy.slot(), kept)?;
    }

    // Apply haste separately in layer 6 rather than as a copiable value (see CR 613.1f).
    let game = run.game();
    let affected = game.state.permanents_in(lands);
    game.state.start_effect_on_set(
        source,
        affected,
        &[LayerChange::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    )?;

    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    if game.table.can(Capability::WorldRule) {
        crate::sba::world::note(game.state, game.table, game.sink)?;
    }
    Ok(Outcome::acted_on(run.state(), lands))
}
