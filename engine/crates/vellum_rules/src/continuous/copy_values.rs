//! Applies copiable values directly to permanents without looking up a live original object
//! (see [CR 707.2]): used when an ability carried printed cards that left a graveyard.
//!
//! Implements: none. Applies copy effects under the rules declared by its parent module.
//!
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_card::{Duration as CardDuration, Objects};
use vellum_kernel::memos::Inherited;

use super::{bound, lasting, layers};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::query::Copiable;
use crate::state::Duration;
use crate::table::Capability;

/// Makes every permanent in `objects` become a copy with `values` for `duration`, with no
/// inherited X or exceptions (see CR 707.2). Refreshes layers and checks designations and the
/// world rule afterwards.
#[cold]
#[inline(never)]
pub(crate) fn apply_printed_copy<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    values: Copiable<L>,
    duration: CardDuration,
) -> Result<Outcome<L>, Full> {
    let attachment = bound::named_holder(run, duration);
    let duration = lasting(duration, run.resolution().entry.controller());
    let holder = if duration == Duration::WhileHolderAttached {
        attachment
    } else if duration.bound_to_source() {
        let (game, resolution) = run.resolving();
        let Some(source) = bound::bound_source(game, resolution, duration) else {
            return Ok(Outcome::NOTHING);
        };
        Some(source)
    } else {
        None
    };
    let source = run.resolution().entry.card();
    let mut copies = run.permanents(objects);
    // An attachment keeps only what it is attached to a copy (see CR 611.2b).
    if duration == Duration::WhileHolderAttached {
        copies = bound::hosts_of(run, holder, copies);
    }
    let one_per_target = matches!(objects, Objects::Target(_));
    let mut became = Bitboard::EMPTY;
    while let Some(mut copy) = run.state().next_permanent(&mut copies) {
        if one_per_target && run.state().has_stacks() && run.state().multiplicity(copy.slot()) > 1 {
            let game = run.game();
            let one = crate::zones::tokens::stack::split_one(game.state, game.sink, copy.slot())?;
            copy = game
                .state
                .permanent_at(one)
                .expect("split token is a permanent");
        }
        let game = run.game();
        if let Some(holder) = holder {
            game.state
                .become_copy_bound(game.table, holder, source, copy, values, duration)?;
        } else {
            game.state
                .become_copy(game.table, source, copy, values, duration)?;
        }
        game.state
            .inherit(game.table, copy.slot(), Inherited::NOTHING)?;
        became.insert(copy.slot());
    }
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    if game.table.can(Capability::WorldRule) {
        crate::sba::world::note(game.state, game.table, game.sink)?;
    }
    Ok(Outcome::acted_on(run.state(), became))
}
