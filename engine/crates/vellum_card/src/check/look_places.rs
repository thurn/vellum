//! Which of a look's ways of choosing may send cards where.

use crate::effect::{Choose, PutTo, Taken};

/// Whether a look's choice names a destination that its way of choosing doesn't have. Only a
/// choice from cards revealed puts the lands among its cards after the rest, and a look's cards
/// are its looker's own, so none enters under another's control.
pub(super) const fn misplaced_take(take: &Taken) -> bool {
    matches!(
        take,
        Taken::Choose(Choose {
            to: PutTo::BattlefieldLandsTapped
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::CastFreeOrBottom,
            ..
        }) | Taken::ChooseLooked(Choose {
            to: PutTo::BattlefieldLandsTapped | PutTo::CastFreeOrBottom,
            ..
        }) | Taken::ChooseRevealed(Choose {
            to: PutTo::BattlefieldUnderYours { .. } | PutTo::CastFreeOrBottom,
            ..
        })
    )
}

/// Whether cards taken up to a total would go somewhere that asks more of them, or some would
/// be kept on top: they go together, onto the battlefield or into the hand unrevealed.
pub(super) const fn misplaced_total(take: &Taken, top: u8) -> bool {
    if let Taken::ChooseTotal(choose) = take {
        top > 0
            || !matches!(
                choose.to,
                PutTo::Battlefield { .. } | PutTo::Hand { reveal: false }
            )
    } else {
        false
    }
}
