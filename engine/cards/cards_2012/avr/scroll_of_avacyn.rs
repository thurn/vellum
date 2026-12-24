// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll of Avacyn {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Draw a card. If you control an Angel, you gain 5 life.
// End of the generated card header.
// Provisional (unread e3eea693fe2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrollOfAvacyn
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Angel),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 5),
            ),
        ])),
    ])
    .card();
