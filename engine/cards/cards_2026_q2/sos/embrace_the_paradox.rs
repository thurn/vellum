// Generated from the card store by `just card header`: notes go below the end marker.
//! Embrace the Paradox {3}{G}{U}
//! Instant
//!
//! Draw three cards. You may put a land card from your hand onto the battlefield tapped.
// End of the generated card header.
// Provisional (unread 0331b2d517ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::EmbraceTheParadox
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(those())
            }),
        ]),
    ]))])
    .card();
