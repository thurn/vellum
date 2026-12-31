//! The counters of a player, given back as a board is arranged from a checkpoint.

use vellum_engine::{Layout, Number as _, Seat, State};

use super::PlayerCounter;

/// Gives `player` the `counters` a checkpoint lists for them. Teammates who share their poison
/// counters each list them all, and the first of them to be arranged has given them to the others.
pub(super) fn arrange<L: Layout>(
    s: &mut State<L>,
    player: Seat,
    counters: &[PlayerCounter],
) -> Result<(), String> {
    for counter in counters {
        let count =
            L::Count::try_from_u64(u64::from(counter.count)).ok_or("too many player counters")?;
        let given = s.player_counters_of(player, counter.kind.0);
        if count > given {
            s.add_player_counters(player, counter.kind.0, count - given)
                .map_err(|_| "player counter store is full")?;
        }
    }
    Ok(())
}
