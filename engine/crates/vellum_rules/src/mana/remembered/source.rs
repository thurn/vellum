//! Which abilities restricted mana pays for where its restriction reads the value that the mana's
//! source chose: "or activate an ability of a creature source of the chosen type."
//!
//! Implements: none. The module above declares the rules of restricted mana.

use vellum_card::{AlsoPays, Filter};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::filter::creature_types;

use crate::card::Words;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::state::State;
use crate::table::GameTable;

/// Whether the object in `slot` passes every part of `filter`, a [`Filter::All`], but the chosen
/// value: the definition check admits no other shape of a source filter that reads one
/// (`Malformed::ChosenSource`).
pub(super) fn may_have_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    slot: L::Slot,
    you: Seat,
    words: &Words,
) -> bool {
    let Filter::All(parts) = filter else {
        return false;
    };
    parts
        .iter()
        .all(|part| matches!(part, Filter::Chosen(_)) || part.matches(s, t, slot, you, words))
}

/// Whether the object in `source` has the value numbered `chosen` that the source of the mana had
/// chosen, where `also` reads one (see [CR 607.2d]): "The second ability refers only to a choice
/// made as a result of the first ability." A changeling is every creature type.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
#[cold]
#[inline(never)]
pub(super) fn has_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    also: AlsoPays,
    source: L::Slot,
    chosen: u8,
) -> bool {
    let Some(Filter::All(parts)) = also.ability_sources() else {
        return true;
    };
    parts.iter().all(|part| {
        let Filter::Chosen(kind) = part else {
            // Asked of the source as the payment started.
            return true;
        };
        ChosenValue::<Small>::of_number(*kind, chosen.into()).is_some_and(|v| {
            v.is_of(
                t,
                s.types(t, source),
                s.colors(t, source),
                creature_types(s, t, source),
            )
        })
    })
}
