// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirgur Nemesis {5}{U}
//! Creature — Serpent, 6/5
//!
//! Defender
//! Megamorph {6}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread c65cbeb2d331, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirgurNemesis
    .keywords(Keywords::DEFENDER)
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{6}{U}")))])
    .card();
