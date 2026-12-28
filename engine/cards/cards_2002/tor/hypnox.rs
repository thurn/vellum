// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypnox {8}{B}{B}{B}
//! Creature — Nightmare Horror, 8/8
//!
//! Flying
//! When this creature enters, if you cast it from your hand, exile all cards from target opponent's
//! hand.
//! When this creature leaves the battlefield, return the exiled cards to their owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hypnox
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
            .target(&TargetSpec::opponent())
            .effect(&exile_linked(hand_of(&target_player()))),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .card();
