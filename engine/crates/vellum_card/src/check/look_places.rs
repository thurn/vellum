//! Which of a look's ways of choosing may send cards where.

use crate::effect::{Choose, PutTo, Taken};

/// Whether a look's choice names a destination that its way of choosing doesn't have. Only a
/// choice from cards revealed puts the lands among its cards after the rest, and a look's cards
/// are its looker's own, so none enters under another's control.
/// One card alone goes to the bottom of the library ([`PutTo::LibraryBottom`]), as the second of two
/// picks: every other card there is among "the rest".
pub(super) const fn misplaced_take(take: &Taken) -> bool {
    puts_on_bottom(take)
        || matches!(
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

const fn puts_on_bottom(take: &Taken) -> bool {
    match take {
        Taken::Choose(choose)
        | Taken::ChooseAmount(choose, _)
        | Taken::ChooseLooked(choose)
        | Taken::ChooseRevealed(choose) => matches!(choose.to, PutTo::LibraryBottom),
        Taken::ChooseElse(first, then) => {
            matches!(first.to, PutTo::LibraryBottom) || matches!(then.to, PutTo::LibraryBottom)
        }
        Taken::ChooseThen(first, then) | Taken::ChooseThenRevealed(first, then) => {
            matches!(first.to, PutTo::LibraryBottom)
                || matches!(then.to, PutTo::LibraryBottom) && (then.count != 1 || then.up_to)
        }
        // [`misplaced_total`] and the check of one card of each kind name the places they allow.
        Taken::ChooseTotal(_)
        | Taken::OneOfEach(..)
        | Taken::None
        | Taken::PutIf { .. }
        | Taken::IntoHand(_)
        | Taken::MayTakeRevealed(_)
        | Taken::MayCastFreeBelow(_)
        | Taken::OneOfEachType
        | Taken::OneOfEachCastNoncreatureType
        | Taken::ExiledOneOfEachType
        | Taken::Alternate { .. }
        | Taken::FaceDownPile { .. }
        | Taken::RevealedPiles { .. }
        | Taken::SeparatedBy { .. }
        | Taken::OpponentSeparatesPiles
        | Taken::ExiledPiles { .. }
        | Taken::FaceDown(_) => false,
    }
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
