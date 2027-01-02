//! Who cast the spell that became a permanent, as a checkpoint records it.

use vellum_engine::layout::Layout;
use vellum_engine::state::Memo;
use vellum_engine::{Seat, State};

use super::Permanent;

/// Who cast the spell the permanent in `slot` was and then lost control of it.
pub(super) fn lost_by<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<u8> {
    s.memos(slot).iter().find_map(|memo| match memo {
        Memo::SpellTakenFrom(player) => Some(player.get()),
        _ => None,
    })
}

/// Has the permanent in `slot` remember who cast it, as `saved` records.
pub(super) fn restore<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    saved: &Permanent,
) -> Result<(), String> {
    let full = |_| "a zone is full".to_owned();
    if saved.cast {
        s.board().remember(slot, Memo::Cast(0)).map_err(full)?;
    }
    if let Some(seat) = saved.cast_by {
        let player = Seat::try_new(seat).ok_or_else(|| format!("no player {seat}"))?;
        (s.board().remember(slot, Memo::SpellTakenFrom(player))).map_err(full)?;
    }
    Ok(())
}
