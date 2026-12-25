// Generated from the card store by `just card header`: notes go below the end marker.
//! Bristlebud Farmer {2}{G}{G}
//! Creature — Plant Druid, 5/5
//!
//! Trample
//! When this creature enters, create two Food tokens. (They're artifacts with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
//! Whenever this creature attacks, you may sacrifice a Food. If you do, mill three cards. You may
//! put a permanent card from among them into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::BristlebudFarmer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 2)),
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Food), 1),
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    mill(you(), 3),
                    may_choose(
                        you(),
                        Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&FOOD]);
