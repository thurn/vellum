//! The mode of a modal triggered ability that says "choose one at random".
//!
//! Implements: none. Picks the mode `casting::modal` locks in (see CR 700.2b).

use vellum_card::{Modal, ModeIx, ModePicks};

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// Whether the mode of `modal`, the triggered ability on top of the stack, is picked at random:
/// it says so, and what lets its controller choose instead
/// ([`vellum_card::ExtraModes::choose_instead`]) doesn't hold as the ability is put on the stack.
#[inline]
pub(super) fn applies<L: Layout>(s: &State<L>, t: &GameTable, modal: &Modal) -> bool {
    modal.choose.random
        && !modal.extra.is_some_and(|extra| {
            super::modal::choosing_trigger(s)
                .is_some_and(|trigger| crate::interpret::holds(s, t, &trigger, &extra.condition))
        })
}

/// One of the modes whose bits `legal`, which has at least one, sets, uniformly at random. The
/// pick is made once, as the ability is put on the stack, so players respond knowing it.
#[cold]
#[inline(never)]
pub(super) fn pick<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    legal: u8,
) -> Result<ModePicks, Full> {
    let last = legal.count_ones() - 1;
    let nth = crate::chance::random_number(s, sink, player, 0, last)?;
    let index = (0..8)
        .filter(|&index| legal & (1 << index) != 0)
        .nth(nth as usize)
        .expect("the draw is one of the legal modes");
    crate::stack::trigger::randomized(s, t, player)?;
    Ok(ModePicks::default().with(ModeIx::new(index)))
}
