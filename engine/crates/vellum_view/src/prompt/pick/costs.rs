//! How the picks that pay a cost are answered.

use vellum_engine::card::Purpose;

/// Whether a pick for `purpose` waits for its button, rather than answer at a click. A sacrifice
/// waits where it pays a cost that can still be cancelled: Arena lights the pick and waits for
/// "Submit 1" (Sweettooth Witch, `LegP5lqmrmY` 1:06:53.5; bargain, `Ex72dU81FNg` 1:12:32.7). A
/// sacrifice that an effect asks for is answered by the click (Archon of Cruelty, `SswBO8aOOgc`
/// 46:37). Blight uses the same distinction so the player can change the creature or
/// cancel the spell before paying, while a blight during resolution still takes one click.
/// A discard used to cast a spell can also be changed before submission.
pub(super) fn waits_for_button(purpose: Purpose, cancellable: bool) -> bool {
    (matches!(
        purpose,
        Purpose::Sacrifice | Purpose::TapCost | Purpose::Blight | Purpose::Discard
    ) && cancellable)
        || matches!(
            purpose,
            Purpose::ReturnToHandCost
                | Purpose::UntapCost
                | Purpose::RemoveCountersAmong
                | Purpose::Behold
                | Purpose::ExileCost
                | Purpose::ExileOtherCost
                | Purpose::Process
                | Purpose::Delve
                | Purpose::KeepByType
                | Purpose::SacrificeByPower
        )
}

/// Whether a pick for `purpose` pays a cost whose spell or ability its player may still cancel.
pub(super) fn may_cancel(purpose: Purpose) -> bool {
    matches!(
        purpose,
        Purpose::ReturnToHandCost
            | Purpose::UntapCost
            | Purpose::RemoveCountersAmong
            | Purpose::Behold
            | Purpose::ExileCost
            | Purpose::ExileOtherCost
            | Purpose::Process
            | Purpose::Delve
            | Purpose::Sacrifice
            | Purpose::Discard
            | Purpose::Blight
            | Purpose::TapCost
            | Purpose::Station
    )
}
