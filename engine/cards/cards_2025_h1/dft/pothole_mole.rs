// Generated from the card store by `just card header`: notes go below the end marker.
//! Pothole Mole {2}{G}
//! Creature — Mole, 2/3
//!
//! When this creature enters, mill three cards, then you may return a land card from your graveyard
//! to your hand. (To mill three cards, put the top three cards of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PotholeMole
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 3),
        sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
    ]))])
    .card();
