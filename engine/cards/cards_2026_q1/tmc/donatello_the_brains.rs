// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, the Brains {2}{U}
//! Legendary Creature — Mutant Ninja Turtle, 2/4
//!
//! If one or more tokens would be created under your control, those tokens plus a Mutagen token are
//! created instead.
//! Partner—Character select (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::DonatelloTheBrains
    .abilities(&[
        Ability::replacing(&Replacement::plus_token(Players::You, &MUTAGEN)),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Character select")),
    ])
    .card()
    .creating(&[&MUTAGEN]);
