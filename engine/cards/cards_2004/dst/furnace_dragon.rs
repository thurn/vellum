// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Dragon {6}{R}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
//! When this creature enters, if you cast it from your hand, exile all artifacts.
// End of the generated card header.
// Provisional (unread cbc82634e5df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
            .effect(&exile(permanents(Filter::Types(Types::ARTIFACT)))),
    ])
    .card();
