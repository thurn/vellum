// Generated from the card store by `just card header`: notes go below the end marker.
//! Adrix and Nev, Twincasters {2}{G}{U}
//! Legendary Creature — Merfolk Wizard, 2/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! If one or more tokens would be created under your control, twice that many of those tokens are
//! created instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdrixAndNevTwincasters
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::replacing(&Replacement::tokens_created(
            Players::You,
            Rewrite::Multiply(2),
        )),
    ])
    .card();
