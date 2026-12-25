// Generated from the card store by `just card header`: notes go below the end marker.
//! Council's Deliberation {1}{U}
//! Instant
//!
//! Draw a card.
//! Whenever you scry, if you control an Island, you may exile this card from your graveyard. If you
//! do, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouncilsDeliberation
    .abilities(&[
        Ability::spell().effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::scries(Players::You))
            .in_graveyard()
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may(you(), &exile(this())),
                if_then(Condition::Did, &draw(you(), 1)),
            ])),
    ])
    .card();
