//! The life each player lost to the combat damage of one step, or to the damage that several
//! sources dealt at once, for the abilities that trigger on losing life.
//!
//! Implements: none. The combat damage module declares the rule of dealing it at once.

use vellum_kernel::Number as _;

use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::{Layout, PerPlayer, Table};
use crate::replacement::event::{self, EventKind, Listens};
use crate::state::{Count, State};
use crate::table::{Capability, GameTable};

/// The life each player had lost this turn before the step's combat damage, in a game with a
/// trigger on losing life, and `None` in any other, which pays one test of its listeners. Such
/// a trigger makes the game count the life lost (`Capability::LifeLost`).
#[inline]
pub(super) fn before<L: Layout>(s: &State<L>, t: &GameTable) -> Option<PerPlayer<L, L::Count>> {
    if t.listens_anywhere().intersects(Listens::LIFE_LOST) {
        Some(before_cold(s, t))
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn before_cold<L: Layout>(s: &State<L>, t: &GameTable) -> PerPlayer<L, L::Count> {
    debug_assert!(
        t.can(Capability::LifeLost),
        "a life loss trigger counts life lost"
    );
    let mut lost: PerPlayer<L, L::Count> = Table::filled(L::Count::ZERO);
    for player in s.players().in_seat_order() {
        lost[player.index()] = s.counted(t, Count::LifeLost, vellum_card::Span::ThisTurn, player);
    }
    lost
}

/// [`announce`] as an event of its own: the damage of the first combat damage step is not dealt
/// at the same time as the second's, nor as anything that came before.
#[cold]
#[inline(never)]
pub(super) fn announce_alone<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    before: &PerPlayer<L, L::Count>,
) -> Result<(), Full> {
    let outer = event::interrupt(s, t);
    announce(s, t, before)?;
    event::resume(s, outer);
    Ok(())
}

/// Before an instruction deals damage, which several sources may at the same time: in a game with an ability that
/// asks who lost exactly so much life, keeps what it does not count yet, and has what each source
/// deals be no loss of its own ([`State::set_losses_summed`]). [`matched_in_all`] ends it.
#[inline]
pub(crate) fn sum<L: Layout>(s: &mut State<L>, t: &GameTable) -> Option<PerPlayer<L, L::Count>> {
    if !t.listens_anywhere().hears(EventKind::LifeLostExactly) {
        return None;
    }
    s.set_losses_summed(true);
    Some(before_cold(s, t))
}

/// After the damage that [`sum`] was asked of, matches what each player lost to all of it.
#[inline]
pub(crate) fn matched_in_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    before: Option<PerPlayer<L, L::Count>>,
) -> Result<(), Full> {
    let Some(before) = before else {
        return Ok(());
    };
    s.set_losses_summed(false);
    for player in s.players().in_seat_order() {
        let lost = since(s, t, &before, player);
        if lost > 0 {
            crate::stack::trigger::life_lost_in_all(s, t, player, lost)?;
        }
    }
    Ok(())
}

/// How much life `player` has lost since `before` was kept.
fn since<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    before: &PerPlayer<L, L::Count>,
    player: Seat,
) -> i64 {
    let now = s.counted(t, Count::LifeLost, vellum_card::Span::ThisTurn, player);
    now.to_i64() - before[player.index()].to_i64()
}

/// After the step's combat damage is dealt, matches one life loss for each player who lost life
/// to it, for all of it: the damage is dealt at once (see CR 510.2), so it is one event, however
/// many sources dealt it. In seat order of the player who lost the life.
#[cold]
#[inline(never)]
fn announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    before: &PerPlayer<L, L::Count>,
) -> Result<(), Full> {
    for player in s.players().in_seat_order() {
        let lost = since(s, t, before, player);
        if lost > 0 {
            life::lost(s, t, player, lost)?;
        }
    }
    Ok(())
}
