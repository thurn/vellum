//! What a player is asked as they choose the objects of a part of a cost.
//!
//! Implements: none. Names the prompts of the costs the parent module pays.

use crate::card::{Chosen, CostAction, Measure, Purpose};
use crate::state::CounterKind;

/// What a player is asked as they choose the objects of a part: the prompts that exist are
/// crew's, which every cost measured in total power is asked with, a waterbend cost's, delve's and the objects taken by other costs.
pub(crate) fn purpose(action: CostAction, chosen: &Chosen) -> Purpose {
    match (action, chosen.measure) {
        (CostAction::Tap, Measure::TotalPower(_)) => Purpose::Crew,
        (CostAction::Tap, Measure::ForMana) => Purpose::Convoke,
        (CostAction::Tap, Measure::ForGeneric(_))
            if crate::casting::convoke::improvises(action, chosen) =>
        {
            Purpose::Improvise
        }
        (CostAction::Tap, Measure::ForGeneric(_) | Measure::ForGenericX) => Purpose::Waterbend,
        (CostAction::Exile, Measure::ForGeneric(_)) => Purpose::Delve,
        (CostAction::Exile, Measure::Count(_) | Measure::ExactlyX | Measure::CountOf(_) | Measure::CardTypes(_))
            if chosen.other =>
        {
            Purpose::ExileOtherCost
        }
        (
            CostAction::Exile,
            Measure::Count(_)
            | Measure::ExactlyX
            | Measure::CountOf(_)
            | Measure::CardTypes(_)
            | Measure::AtLeast(_)
            | Measure::TotalManaValue(_)
            | Measure::ManaSymbols(..)
            | Measure::TotalManaValueX,
        )
        | (CostAction::ExileAny | CostAction::ExileFromOneGraveyard, Measure::Count(_)) => {
            Purpose::ExileCost
        }
        (
            CostAction::ReturnToHand | CostAction::BeamUp { .. },
            Measure::Count(_) | Measure::ExactlyX,
        ) => Purpose::ReturnToHandCost,
        (
            CostAction::Sacrifice,
            Measure::Count(_)
            | Measure::ExactlyX
            | Measure::AtLeast(_)
            | Measure::DifferentNames(_)
            | Measure::SameName(_)
            | Measure::EachOf(_)
            | Measure::UpTo(_)
            | Measure::All
            | Measure::HalfUp,
        ) => Purpose::Sacrifice,
        (
            CostAction::Tap,
            Measure::Count(1) | Measure::AtLeast(_) | Measure::SharedCreatureType(_),
        ) => Purpose::TapCost,
        (CostAction::Tap, Measure::ExactlyX) => Purpose::TapX,
        (CostAction::Untap, Measure::Count(_)) => Purpose::UntapCost,
        (CostAction::Process | CostAction::PutExiledWithThis, Measure::Count(_)) => {
            Purpose::Process
        }
        (CostAction::RemoveCounter(_), Measure::Count(_) | Measure::ExactlyX)
        | (CostAction::RemoveCountersFromOne, Measure::ExactlyX) => Purpose::RemoveCountersAmong,
        (
            CostAction::PutCounters(CounterKind::MinusOne, _)
            | CostAction::PutXCounters(CounterKind::MinusOne),
            Measure::Count(_),
        ) => Purpose::Blight,
        (
            CostAction::Tap
            | CostAction::PutCounters(..)
            | CostAction::PutXCounters(_)
            | CostAction::Choose
            | CostAction::Reveal
            | CostAction::Bottom,
            Measure::Count(_),
        )
        | (CostAction::Reveal, Measure::SharedColor(_) | Measure::ExactlyX) => Purpose::Choose,
        (
            CostAction::Discard | CostAction::PutOnTop,
            Measure::Count(_)
            | Measure::ExactlyX
            | Measure::DifferentNames(_)
            | Measure::SameName(_),
        ) => Purpose::Discard,
        _ => unreachable!("the card table refuses a cost the engine cannot pay"),
    }
}
