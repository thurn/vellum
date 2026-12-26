// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Quarry
//! Land
//!
//! At the beginning of the end step, if you control no creatures, sacrifice this land.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 10e6bebac2fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranQuarry
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
