// Generated from the card store by `just card header`: notes go below the end marker.
//! Through the Forest Gate {6}{G}{G}
//! Sorcery
//!
//! Look at the top twenty cards of your library, put any number of land cards from among them onto
//! the battlefield tapped, then shuffle. You gain 8 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: Filter::Types(Types::LAND),
    to: PutTo::Battlefield { tapped: true },
    different: None,
};

pub static CARD: CardDef = Printed::ThroughTheForestGate
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_looking(
            you(),
            Amount::Fixed(20),
            Taken::Choose(&LANDS),
            LibraryRest::Shuffled,
        ),
        gain_life(you(), 8),
    ]))])
    .card();
