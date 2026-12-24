// Generated from the card store by `just card header`: notes go below the end marker.
//! Statute of Denial {2}{U}{U}
//! Instant
//!
//! Counter target spell. If you control a blue creature, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 66d9275f3f9c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StatuteOfDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Colors(Colors::BLUE),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &sequence(&[draw(you(), 1), discard(you(), 1)]),
            ),
        ]))])
    .card();
