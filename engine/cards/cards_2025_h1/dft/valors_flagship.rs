// Generated from the card store by `just card header`: notes go below the end marker.
//! Valor's Flagship {4}{W}{W}{W}
//! Legendary Artifact — Vehicle, 7/7
//!
//! Flying, first strike, lifelink
//! Crew 3
//! Cycling {X}{2}{W} ({X}{2}{W}, Discard this card: Draw a card.)
//! When you cycle this card, create X 1/1 colorless Pilot creature tokens with "This token saddles
//! Mounts and crews Vehicles as though its power were 2 greater."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::PILOT;

pub static CARD: CardDef = Printed::ValorsFlagship
    .keywords(
        Keywords::FLYING
            .union(Keywords::FIRST_STRIKE)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[
        Ability::crew(3),
        Ability::cycling(mana("{X}{2}{W}")),
        Ability::when_cycled(&create_tokens_arriving(
            you(),
            &PILOT,
            Amount::X,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&PILOT]);
