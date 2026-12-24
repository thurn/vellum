// Generated from the card store by `just card header`: notes go below the end marker.
//! Historian of Zhalfir {2}{U}{U}
//! Creature — Human Wizard, 3/3
//!
//! Whenever this creature attacks, if you control a Teferi planeswalker, draw a card.
// End of the generated card header.
// Provisional (unread 30060d9c6d12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HistorianOfZhalfir
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Teferi),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1))])
    .card();
