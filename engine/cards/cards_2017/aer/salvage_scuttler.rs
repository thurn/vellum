// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvage Scuttler {4}{U}
//! Creature — Crab, 4/4
//!
//! Whenever this creature attacks, return an artifact you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 58b95720223e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvageScuttler
    .abilities(&[whenever_attacks(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Battlefield, &you(), Filter::Types(Types::ARTIFACT)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
