//! How the picks that pay a cost are answered.

use vellum_engine::card::Purpose;

/// Whether a pick for `purpose` waits for its button, rather than answer at a click.
pub(super) fn waits_for_button(purpose: Purpose) -> bool {
    matches!(
        purpose,
        Purpose::ReturnToHandCost
            | Purpose::RemoveCountersAmong
            | Purpose::Behold
            | Purpose::ExileCost
            | Purpose::ExileOtherCost
            | Purpose::ForageCost
            | Purpose::Delve
            | Purpose::KeepByType
    )
}

/// Whether a pick for `purpose` pays a cost whose spell or ability its player may still cancel.
pub(super) fn may_cancel(purpose: Purpose) -> bool {
    matches!(
        purpose,
        Purpose::ReturnToHandCost
            | Purpose::RemoveCountersAmong
            | Purpose::Behold
            | Purpose::ExileCost
            | Purpose::ExileOtherCost
            | Purpose::Delve
            | Purpose::ForageCost
            | Purpose::Sacrifice
            | Purpose::Station
    )
}
