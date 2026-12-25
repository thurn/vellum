// Generated from the card store by `just card header`: notes go below the end marker.
//! Well of Discovery {6}
//! Artifact
//!
//! At the beginning of your end step, if you control no untapped lands, draw a card.
// End of the generated card header.
// Provisional (unread 18420973a4b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WellOfDiscovery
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
            .effect(&draw(you(), 1)),
    ])
    .card();
