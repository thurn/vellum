// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage's Dousing {2}{U}
//! Kindred Instant — Wizard
//!
//! Counter target spell unless its controller pays {3}. If you control a Wizard, draw a card.
// End of the generated card header.
// Provisional (unread 521821c532c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SagesDousing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{3}")),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Wizard),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();
