// Generated from the card store by `just card header`: notes go below the end marker.
//! Shepherd of the Clouds {4}{W}
//! Creature — Pegasus, 4/3
//!
//! Flying, vigilance
//! When this creature enters, return target permanent card with mana value 3 or less from your
//! graveyard to your hand. Return that card to the battlefield instead if you control a Mount.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShepherdOfTheClouds
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &return_to_battlefield(target()),
            &return_to_hand(target()),
        ))])
    .card();
