// Generated from the card store by `just card header`: notes go below the end marker.
//! Pir, Imaginative Rascal {2}{G}
//! Legendary Creature — Human, 1/1
//!
//! Partner with Toothy, Imaginary Friend (When this creature enters, target player may put Toothy
//! into their hand from their library, then shuffle.)
//! If one or more counters would be put on a permanent your team controls, that many plus one of
//! each of those kinds of counters are put on that permanent instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PirImaginativeRascal
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Toothy, Imaginary Friend")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Toothy, Imaginary Friend"),
        )),
        Ability::replacing(&Replacement::counters_put(
            &Filter::Whose(&Players::You),
            None,
            false,
            Rewrite::Plus(1),
        )),
    ])
    .card();
