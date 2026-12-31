//! When two views are equal.

use super::PlayerView;

/// Two views are equal when they show the same: a view's script is how one screen came to it,
/// not part of it. A game and its replay end on equal views, the replay's reached with no
/// view before it.
impl PartialEq for PlayerView {
    fn eq(&self, other: &PlayerView) -> bool {
        shown(self) == shown(other)
    }
}

/// Everything of `view` but its script: a field added to a view is named here, or this does
/// not compile.
fn shown(view: &PlayerView) -> impl PartialEq + '_ {
    let PlayerView {
        match_view,
        status,
        waiting_for,
        vote_for,
        joined_total,
        handling,
        pending_attackers,
        turn,
        day_night,
        players,
        places,
        shared,
        battlefield,
        objects,
        stack,
        damage_effects,
        stops,
        events,
        undone,
        settlement,
        script: _,
    } = view;
    (
        (status, waiting_for, vote_for, joined_total),
        handling,
        pending_attackers,
        (turn, day_night),
        (players, places),
        (shared, battlefield),
        objects,
        (stack, damage_effects),
        stops,
        events,
        (undone, settlement, match_view),
    )
}
