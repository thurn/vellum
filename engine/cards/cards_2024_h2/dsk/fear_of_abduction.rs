// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Abduction {4}{W}{W}
//! Enchantment Creature — Nightmare, 5/5
//!
//! As an additional cost to cast this spell, exile a creature you control.
//! Flying
//! When this creature enters, exile target creature an opponent controls.
//! When this creature leaves the battlefield, put each card exiled with it into its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfAbduction
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .additional_cost(&[CostPart::exile(
        1,
        Zone::Battlefield,
        creature_you_control(),
    )])
    .card();
