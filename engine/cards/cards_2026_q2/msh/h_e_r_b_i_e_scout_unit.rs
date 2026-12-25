// Generated from the card store by `just card header`: notes go below the end marker.
//! H.E.R.B.I.E. Scout Unit {4}
//! Artifact Creature — Robot Scout, 2/1
//!
//! Flying
//! When this creature enters, draw a card, then you may put a land card from your hand onto the
//! battlefield tapped.
// End of the generated card header.
// Provisional (unread 2e24a1078a61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::HERBIEScoutUnit
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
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
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
