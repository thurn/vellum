// Generated from the card store by `just card header`: notes go below the end marker.
//! Well of Life {4}
//! Artifact
//!
//! At the beginning of your end step, if you control no untapped lands, you gain 2 life.
// End of the generated card header.
// Provisional (unread 7732c8d32668, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WellOfLife
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Not(&Filter::Tapped),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
