// Generated from the card store by `just card header`: notes go below the end marker.
//! Scalestorm Summoner {2}{R}
//! Creature — Human Warlock, 3/3
//!
//! Whenever this creature attacks, create a 3/1 red Dinosaur creature token if you control a
//! creature with power 4 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Scalestorm Summoner
static DINOSAUR: CardDef = Token::DinosaurToken.card();

pub static CARD: CardDef = Printed::ScalestormSummoner
    .abilities(&[whenever_attacks(&if_then(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                power_at_least(4),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &create_tokens(you(), &DINOSAUR, 1),
    ))])
    .card()
    .creating(&[&DINOSAUR]);
