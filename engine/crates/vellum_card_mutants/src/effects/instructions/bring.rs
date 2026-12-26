//! Neighbouring values of [`Effect::Bring`]: another object exiled, or another permanent whose
//! leaving ends the exile. What its other instructions bring is fixed by the card's whole clause.

use vellum_card::{Bring, Effect};

use super::super::super::operands::{objects_in, objects_of};
use super::Kind;

pub(super) fn neighbours(bring: Bring, add: &mut impl FnMut(Kind, String, Effect)) {
    match bring {
        Bring::ExileUntilLeaves { objects, anchor } => {
            let exile =
                |objects, anchor| Effect::Bring(Bring::ExileUntilLeaves { objects, anchor });
            objects_of(objects, |objects| exile(objects, anchor), add);
            for (name, other) in objects_in(anchor, &|anchor| exile(objects, anchor)) {
                add(
                    Kind::EffectObjects,
                    format!("until: {name}"),
                    exile(objects, other),
                );
            }
        }
        Bring::SearchZonesOrOutside { .. }
        | Bring::ExileUntilCastOne { .. }
        | Bring::SizedTokensArriving(..)
        | Bring::PlayFromOutsideThisTurn
        | Bring::ExchangeHandAndLibrary(_) => {}
    }
}
