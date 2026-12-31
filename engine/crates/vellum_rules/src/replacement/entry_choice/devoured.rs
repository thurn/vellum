//! What a permanent remembers of the permanents it devoured as it entered.
//!
//! Implements: none. The parent module declares devour (see CR 702.82).

use vellum_card::{Amount, Filter, Node};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Entry, Sink};
use crate::replacement::{Move, entering_values, selected_copy};
use crate::state::{Memo, State};
use crate::table::{Capability, GameTable};

/// How many of `picked`, which `player` is about to sacrifice to the devour ability of the
/// permanent that `m` moves, pass the filter of the [`Amount::DevouredMatching`] its face asks, and
/// 0 for a face that asks none. They are still on the battlefield, so each is read as it last
/// exists there (see CR 608.2h). A permanent entering as a copy asks what the copied face asks. One
/// AND in a game with no card that asks.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(super) fn matching<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    m: &Move<L>,
    (player, picked): (Seat, Bitboard<L::Slot>),
) -> Result<L::Count, Full> {
    if !t.can(Capability::ReadsDevoured) {
        return Ok(L::Count::ZERO);
    }
    let copied = selected_copy(sink, m.slot);
    let face = entering_values(s, t, m.slot, m.entry, copied).face(t);
    let mut asked: Option<&'static Filter> = None;
    for ability in face.abilities {
        ability.walk(&mut |node| {
            if let Node::Amount(&Amount::DevouredMatching(_, filter)) = node {
                debug_assert!(
                    asked.is_none_or(|asked| asked == filter),
                    "a permanent remembers one number of what it devoured"
                );
                asked = Some(filter);
            }
        });
    }
    let Some(filter) = asked else {
        return Ok(L::Count::ZERO);
    };
    let words = crate::card::Words::NONE;
    let passing = picked.filter(|slot| filter.matches(s, t, slot, player, &words));
    L::Count::try_from_u64(s.each_token(passing).count()).ok_or(Full::here())
}

/// Has the permanent in `slot`, which devoured something as it entered as `entry` says, remember
/// how many, and how many passed the filter its face asks about, in a game with a card that reads
/// such a number (see CR 702.82b). Its own face need not: Mirrorweave can make a permanent that
/// devoured a creature a copy of Hellkite Hatchling, which asks what "that creature — not the
/// original Hellkite Hatchling — devoured" by its ruling. Out of line: only a permanent that
/// devoured comes here.
#[cold]
#[inline(never)]
pub(in crate::replacement) fn remember_devoured<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &Entry<L>,
) -> Result<(), Full> {
    if t.can(Capability::ReadsDevoured) {
        s.remember(slot, Memo::Devoured(entry.devoured))?;
        if !entry.devoured_matching.is_zero() {
            s.remember(slot, Memo::DevouredMatching(entry.devoured_matching))?;
        }
    }
    Ok(())
}
