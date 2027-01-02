//! Pays the random parts of a cost after every other part of it: a discard of cards chosen at
//! random from the payer's hand ([`crate::card::CostPart::DiscardAtRandom`]), and a die roll
//! ([`crate::card::CostPart::RollDie`]).
//!
//! Implements: none. Pays random costs last, as the parent module's payment order says.

use crate::card::{CostAction, CostPart};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Sink};
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::reference::Hand;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::super::steps::top;
use super::paid::keeps_paid;
use super::part_at;
use crate::ids::Seat;

/// Whether `player`, casting or activating with the object in `slot`, has `n` other cards in
/// hand to discard at random ([CR 118.3]): "A player can't pay a cost without having the
/// necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(in crate::casting) fn covers<L: Layout>(
    s: &State<L>,
    player: Seat,
    slot: L::Slot,
    n: u64,
) -> bool {
    let mut hand = s.cards_in(player, Hand).slots();
    hand.remove(slot);
    u64::from(s.unstacked(hand).count()) >= n
}

/// Pays the random parts of the cost of the spell or ability on top of the stack, once every other
/// part of it is paid (see [CR 601.2h]): "First, they pay all costs that don't involve random
/// elements or moving objects from the library to a public zone, in any order."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub(super) fn pay_last<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    discard(s, t, sink)?;
    if let Some(sides) = (top(s).ability_in(t)).and_then(|ability| ability.cost().rolls_die()) {
        roll(s, t, sink, sides)?;
    }
    Ok(())
}

/// Rolls the die of an ability's cost. The result becomes the X of the ability on the stack, where a
/// copy of the ability has it too (see CR 707.10).
#[cold]
#[inline(never)]
fn roll<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    sides: u8,
) -> Result<(), Full> {
    let (player, source) = (top(s).controller(), top(s).source());
    let game = &mut Game::new(s, t, sink);
    let result = crate::actions::dice::total(game, player, source, (1, sides))?;
    s.announce_x(L::Count::try_from_u64(result.into()).ok_or_else(Full::here)?);
    Ok(())
}

/// Discards the cards the cost of the spell or ability on top of the stack asks for at random, once every
/// other part of it is paid (see [CR 601.2h]): "First, they pay all costs that don't involve
/// random elements or moving objects from the library to a public zone, in any order. Then they
/// pay all remaining costs in any order."
///
/// For a single discarded card whose ability reads what was discarded, the card is recorded on
/// the stack entry before it moves so `State::record_departing_sources` keeps its last-known
/// information (see [CR 608.2h]).
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn discard<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<(), Full> {
    let entry = top(s);
    let asked = (0..u8::MAX)
        .map_while(|index| part_at(s, t, entry, index))
        .find_map(|part| {
            if let CostPart::DiscardAtRandom(n) = part {
                Some(u64::from(*n))
            } else {
                (*part == CostPart::DiscardAtRandomX).then(|| entry.x.to_u64())
            }
        });
    let Some(n) = asked.filter(|&n| n > 0) else {
        return Ok(());
    };
    let player = entry.controller();
    let keeps_one = n == 1 && keeps_paid(t, entry, CostAction::Discard, None);
    let mut hand = s.cards_in(player, Hand).slots();
    crate::chance::track_discard_candidates(
        s,
        t,
        sink,
        player,
        hand,
        i64::try_from(n).unwrap_or(i64::MAX),
    );
    let mut ordered = L::Queue::<L::Slot, 128>::default();
    let picked = usize::try_from(n)
        .unwrap_or(usize::MAX)
        .min(s.unstacked(hand).count() as usize);
    for _ in 0..picked {
        let slot = crate::chance::pick_at_random(s, t, sink, hand)?;
        hand.remove(slot);
        ordered.push(slot)?;
    }
    if keeps_one && let Some(&slot) = ordered.as_slice().first() {
        let object = s.object_ref(slot);
        s.record_paid_object(object);
    }
    if !ordered.as_slice().is_empty() {
        event::discard_in_order(s, t, sink, player, ordered.as_slice())?;
        crate::stack::trigger::randomized(s, t, player)?;
    }
    Ok(())
}
