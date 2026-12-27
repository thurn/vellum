// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Glory's Rise {5}{W}{W}
//! Creature — Angel, 4/6
//!
//! Flying
//! When this creature enters, exile all Zombies, then return all Human creature cards from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfGlorysRise
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        exile(permanents(Filter::Subtype(Subtype::Zombie))),
        put_onto_battlefield(&onto_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Human),
            ]),
        ))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
