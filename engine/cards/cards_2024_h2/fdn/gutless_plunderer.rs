// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutless Plunderer {2}{B}
//! Creature — Skeleton Pirate, 2/2
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Raid — When this creature enters, if you attacked this turn, look at the top three cards of your
//! library. You may put one of those cards back on top of your library. Put the rest into your
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutlessPlunderer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&dig_up_to_top(
        you(),
        Amount::Fixed(3),
        Taken::None,
        1,
        LibraryRest::Graveyard,
    ))
    .only_if(&Condition::AttackedThisTurn(you()))])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();

