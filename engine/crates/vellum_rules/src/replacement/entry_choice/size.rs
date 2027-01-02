//! The power and toughness that a permanent takes, as it enters, from what its own replacement
//! sacrificed ([`vellum_card::EntryAction::SacrificeForSize`]) or from two dice that its controller
//! rolls ([`vellum_card::Rewrite::EnterWithRolledBasePt`]).
//!
//! Implements: none. The parent module declares the choice (see CR 614.12a).

use vellum_kernel::Number as _;
use vellum_kernel::event::EnteringCopy;
use vellum_kernel::store::Duration;

use super::sacrifice;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::replacement::{Move, entering_values, selected_copy};
use crate::state::State;
use crate::table::GameTable;

/// Sacrifices `picked` for the permanent that `m` moves, whose power becomes their total power and
/// whose toughness becomes their total toughness, each read as it last is on the battlefield (see
/// CR 608.2h). Out of line: only such a permanent comes here.
#[cold]
#[inline(never)]
pub(super) fn sacrificed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: Move<L>,
    picked: Bitboard<L::Slot>,
) -> Result<Move<L>, Full> {
    let (power, toughness) =
        s.each_token(picked)
            .fold((0i64, 0i64), |(power, toughness), slot, tokens| {
                let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
                let total = |sum: i64, one: i64| sum.saturating_add(one.saturating_mul(tokens));
                (
                    total(power, s.power(t, slot).to_i64()),
                    total(toughness, s.toughness(t, slot).to_i64()),
                )
            });
    if !picked.is_empty() {
        sacrifice(s, t, sink, m.slot, picked)?;
    }
    sized(s, t, sink, m, (power, toughness))
}

/// `player` rolls a die with `sides` faces for the power of the permanent that `m` moves, and then
/// one for its toughness ([`vellum_card::Rewrite::EnterWithRolledBasePt`]). Each is a roll of its own:
/// what players do about the first, and what it changes, is done before the second is rolled. The
/// permanent is not on the battlefield yet, so it changes neither itself.
#[cold]
#[inline(never)]
pub(super) fn rolled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: Move<L>,
    player: Seat,
    sides: u8,
) -> Result<Move<L>, Full> {
    let source = Some(s.object_ref(m.slot));
    let game = &mut Game::new(s, t, sink);
    let power = crate::actions::dice::rolled_total(game, player, source, (1, sides))?;
    let toughness = crate::actions::dice::rolled_total(game, player, source, (1, sides))?;
    sized(s, t, sink, m, (power, toughness))
}

/// The permanent that `m` moves enters with a base power of `power` and a base toughness of
/// `toughness`. The numbers join its copiable values, those of what it enters as a copy of if it does
/// (see [CR 707.2]): "The copiable values are the values derived from the text printed on the object ...
/// as modified by other copy effects, by its face-down status, and by “as . . . enters” and “as . . .
/// is turned face up” abilities that set power and toughness". So a copy of the permanent has them,
/// and it keeps them if it loses its abilities.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
fn sized<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: Move<L>,
    (power, toughness): (i64, i64),
) -> Result<Move<L>, Full> {
    let values = entering_values(s, t, m.slot, m.entry, selected_copy(sink, m.slot));
    // Nothing to set: it is that size already.
    let now = (
        vellum_kernel::Number::to_i64(values.power(t)),
        vellum_kernel::Number::to_i64(values.toughness(t)),
    );
    if now == (power, toughness) {
        return Ok(m);
    }
    let sized = values.recorded(t).with_defined_pt(t, power, toughness)?;
    let copies = sink.copies.as_mut_slice();
    if let Some(copy) = copies.iter_mut().rfind(|copy| copy.copier == m.slot) {
        copy.values = sized;
    } else {
        sink.copies.push(EnteringCopy {
            copier: m.slot,
            original_face: m.entry.face,
            values: sized,
            duration: Duration::Indefinite,
        })?;
    }
    Ok(m)
}
