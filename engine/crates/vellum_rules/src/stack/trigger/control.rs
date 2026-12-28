//! Matching permanents that came under another player's control
//! ([`EventKind::ControlChanged`]).
//!
//! Implements: none. Matches control changes against the abilities that look back in time.

use super::{fire_through, match_delayed_event, visit_kind};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, MatchedEvent};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// Matches `changes`, permanents that changed control at one time, each with the player who
/// controlled it and the player who now does, against the listeners of the game and the delayed
/// triggers waiting. Each permanent is one event (see [CR 603.2c]): "An ability triggers only once
/// each time its trigger event occurs. However, it can trigger repeatedly if one event contains
/// multiple occurrences."
///
/// The abilities look back in time (see [CR 603.10d]): "Abilities that trigger when a player loses
/// control of an object or when a player’s opponent gains control of an object from that player
/// look back in time." So a permanent that changed control itself has its ability matched for
/// the player who controlled it before, who controls the triggered ability too. "When you gain
/// control" is the exception (see [`vellum_card::Trigger::control_changes`]).
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
/// [CR 603.10d]: https://yawgatog.com/resources/magic-rules/#R60310d
#[cold]
#[inline(never)]
pub(crate) fn match_control_changes<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    changes: &[(ObjectRef<L>, Seat, Seat)],
) -> Result<(), Full> {
    for &(object, from, to) in changes {
        let e = MatchedEvent::ControlChanged { object, from, to };
        visit_kind(
            s,
            t,
            EventKind::ControlChanged,
            &mut |s, trigger, mut of, words| {
                let before = changes
                    .iter()
                    .find(|(changed, ..)| of.source == Some(*changed));
                // "When you gain control" doesn't look back: it is the new controller's
                // ability, as they control its source when it triggers (see CR 603.3a).
                if let Some(&(_, before, _)) = before
                    && trigger.whose != vellum_card::Players::You
                {
                    of.controller = before.into();
                }
                fire_through(s, t, trigger, of, &e, words)
            },
        )?;
        if !s.delayed().is_empty() {
            match_delayed_event(s, t, &e)?;
        }
    }
    Ok(())
}
