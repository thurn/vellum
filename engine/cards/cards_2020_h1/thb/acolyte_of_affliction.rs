// Generated from the card store by `just card header`: notes go below the end marker.
//! Acolyte of Affliction {2}{B}{G}
//! Creature — Human Cleric, 2/3
//!
//! When this creature enters, mill two cards, then you may return a permanent card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread a820a1b29ae3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcolyteOfAffliction
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 2),
        sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
    ]))
    .joined(&[vellum_card::Join::Then])])
    .card();
