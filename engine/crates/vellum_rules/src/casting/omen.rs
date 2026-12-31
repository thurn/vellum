//! Shuffling a resolving Omen into its owner's library.
//!
//! Implements: CR 721.3c, CR 721.3d

use vellum_kernel::reference::Spell;

use crate::actions::shuffle;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::event::{Reason, Sink};
use crate::state::{StackEntry, State, Zone};
use crate::table::GameTable;

use super::leave_stack;

/// Finishes a successfully resolved Omen ([CR 721.3d]): "As an Omen spell resolves, its
/// controller shuffles it into its owner’s library instead of putting it into its owner’s
/// graveyard as it resolves." The library is shuffled even if the card went elsewhere, as one
/// cast with flashback does (see [CR 701.24c]): "that library is shuffled even if none of those
/// objects are in the zone they’re expected to be in or an effect causes all of those objects to
/// be moved to another zone". So it is for a copy, which counts as cast as an Omen
/// ([CR 721.3c]): "Any rule or effect that refers to a spell cast as an Omen refers to the copy
/// as well." The copy ceases to exist in the library as a state-based action (see CR 704.5e).
///
/// A card with no owner, of a library the players share, is shuffled in by its controller.
///
/// [CR 701.24c]: https://yawgatog.com/resources/magic-rules/#R70124c
/// [CR 721.3c]: https://yawgatog.com/resources/magic-rules/#R7213c
/// [CR 721.3d]: https://yawgatog.com/resources/magic-rules/#R7213d
pub(super) fn finish_omen<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
) -> Result<(), Full> {
    let owner = s.object(spell.slot()).owner();
    leave_stack(s, t, sink, entry, Zone::Library, Reason::Resolve)?;
    // The spell that is finishing resolving causes its controller's shuffle.
    let outer = sink.resolving_for.replace(entry.controller());
    let done = shuffle::shuffle(
        &mut Game::new(s, t, sink),
        owner.unwrap_or(entry.controller()),
    );
    sink.resolving_for = outer;
    done
}
