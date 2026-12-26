// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmervoid
//! Land
//!
//! At the beginning of the end step, if you control no artifacts, sacrifice this land.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 61e52878e800, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glimmervoid
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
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
