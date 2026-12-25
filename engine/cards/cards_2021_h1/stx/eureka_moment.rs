// Generated from the card store by `just card header`: notes go below the end marker.
//! Eureka Moment {2}{G}{U}
//! Instant
//!
//! Draw two cards. You may put a land card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (unread 3311c9ad6457, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EurekaMoment
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ]),
    ]))])
    .card();
