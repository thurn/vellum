//! A color, creature type or basic land type that a resolving effect gives permanents, chosen
//! by its controller ([`Modification::Chosen`]).
//!
//! Implements: none. Settles the value that a modification of a resolving effect names.

use vellum_card::{ChosenKind, Modification};
use vellum_kernel::effects::Resolved;
use vellum_kernel::reference::Permanents;

use crate::card::Stop;
use crate::interpret::{Run, choices, no_primitive};
use crate::layout::Layout;
use crate::state::LayerChange;

/// The change `modification`, a [`Modification::Chosen`] of `kind`, makes to `permanents`: with
/// the value of that kind this resolution chose before it, as "each land you control becomes
/// that type" reads it, else with one the controller chooses now, as "becomes the color of your
/// choice" asks (see [CR 608.2d]): "If an effect of a spell or ability offers any choices other
/// than choices already made as part of casting the spell, activating the ability, or otherwise
/// putting the spell or ability on the stack, the player announces these while applying the
/// effect." The change holds the value, so nothing chosen later alters it. `None` when it
/// changes nothing: an effect on no permanent, which asks nothing, or the addition of a
/// creature type that no card of the game names.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn settled<L: Layout>(
    run: &mut Run<'_, '_, L>,
    modification: Modification,
    kind: ChosenKind,
    permanents: Permanents<L>,
) -> Result<Option<LayerChange<L>>, Stop> {
    if permanents.is_empty() {
        return Ok(None);
    }
    let earlier = run.chosen_value().filter(|value| value.kind() == kind);
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let value = match earlier {
        Some(value) => value,
        None => choices::catalog(game, resolution, you, kind, permanents.slots())?,
    };
    let words = resolution.words(game);
    match LayerChange::resolve(modification, game.table, you, &words, &|| Some(value))? {
        Resolved::Apply(change) => Ok(Some(change)),
        Resolved::Skip => Ok(None),
        Resolved::ReadInLayers => no_primitive(&modification),
    }
}
