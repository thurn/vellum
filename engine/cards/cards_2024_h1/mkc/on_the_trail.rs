// Generated from the card store by `just card header`: notes go below the end marker.
//! On the Trail {1}{G}
//! Enchantment
//!
//! Whenever you draw your second card each turn, you may put a land card from your hand onto the
//! battlefield tapped.
// End of the generated card header.
// Provisional (unread 18cddac92995, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::OnTheTrail
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&sequence(&[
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
        ])),
    ])
    .card();
