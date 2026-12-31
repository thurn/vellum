//! The filters of the cards an [`crate::Effect::Dig`] may take.

use crate::effect::{Choose, Taken};
use crate::filter::Filter;

/// The filter of the cards an [`crate::Effect::Dig`] may take, where it has one.
pub(super) const fn taken_of(take: &Taken) -> Option<&Filter> {
    match take {
        // Any card has no filter to read, as a plain "put two of them into your hand".
        Taken::None
        | Taken::PutIf { .. }
        | Taken::OneOfEachType
        | Taken::OneOfEachCastNoncreatureType
        | Taken::ExiledOneOfEachType
        | Taken::IntoHand(_)
        | Taken::MayCastFreeBelow(_)
        | Taken::MayCastFree
        | Taken::RevealMayCastBelowOrHand(_)
        | Taken::RevealMayCastFreeAtMost(_)
        | Taken::Alternate { .. }
        | Taken::FaceDownPile { .. }
        | Taken::RevealedPiles { .. }
        | Taken::OneFromRevealedPileRestBottom { .. }
        | Taken::SeparatedBy { .. }
        | Taken::OpponentSeparatesPiles
        | Taken::ExiledPiles { .. }
        | Taken::SearchOneOfTwoPiles { .. }
        | Taken::ExiledFaceDownPile { .. }
        | Taken::FaceDown(_)
        | Taken::Choose(Choose {
            filter: Filter::Any,
            ..
        })
        | Taken::ChooseLooked(Choose {
            filter: Filter::Any,
            ..
        })
        | Taken::ChooseRevealed(Choose {
            filter: Filter::Any,
            ..
        })
        | Taken::ChooseAmount(
            Choose {
                filter: Filter::Any,
                ..
            },
            _,
        ) => None,
        // The first pick of two is of any card ([`crate::Effect::Dig`]'s check).
        Taken::Choose(Choose { filter, .. })
        | Taken::ChooseLooked(Choose { filter, .. })
        | Taken::ChooseRevealed(Choose { filter, .. })
        | Taken::ChooseAmount(Choose { filter, .. }, _)
        | Taken::ChooseThen(_, Choose { filter, .. })
        | Taken::ChooseThenRevealed(_, Choose { filter, .. })
        | Taken::ChooseElse(Choose { filter, .. }, _)
        | Taken::MayTakeRevealed(filter)
        | Taken::RevealAllMatching { filter, .. }
        | Taken::RandomRevealed { filter, .. } => Some(filter),
        // Its prompts say which pair each one asks about.
        Taken::OneOfEachColorPair => Some(&Filter::COLOR_PAIRS),
        Taken::OneOfEachThenOne { kinds, .. } => Some(kinds),
        Taken::OneOfEach(filter, _)
        | Taken::OneOfEachLooked(filter)
        | Taken::ExileThenShare { filter, .. } => Some(filter),
        Taken::ChooseTotal(choose) => Some(&choose.filter),
        Taken::ChooseRevealedTotal { choice, .. } => Some(&choice.filter),
    }
}

/// The filter of the first of an [`crate::Effect::Dig`]'s two picks, where it names a kind of card.
pub(super) const fn first_taken_of(take: &Taken) -> Option<&Filter> {
    if let Taken::ChooseThen(first, _) | Taken::ChooseThenRevealed(first, _) = take
        && !matches!(first.filter, Filter::Any)
    {
        Some(&first.filter)
    } else {
        None
    }
}
