//! The limit of a choice of several cards that the oracle scripts ask about.

use vellum_card::{Effect, PickLimit};

/// `MostOfEach` for one card of each kind, as many as there are.
pub(crate) fn fact(effect: &Effect) -> Option<String> {
    match effect {
        Effect::ChooseCards {
            limit: limit @ PickLimit::MostOfEach,
            ..
        } => Some(super::variant(limit)),
        _ => None,
    }
}
