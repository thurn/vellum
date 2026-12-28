// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael, the Muscle {4}{R}
//! Legendary Creature — Mutant Ninja Turtle, 4/4
//!
//! Double all damage that creatures you control with counters on them would deal.
//! When Raphael enters, create a Mutagen token.
//! Partner—Character select (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::RaphaelTheMuscle
    .abilities(&[
        Ability::replacing(&damage_times(
            &const {
                DamageMatch {
                    source: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        with_any_counter(),
                    ]),
                    to: None,
                    combat: None,
                }
            },
            2,
        )),
        when_enters(&create_tokens(you(), &MUTAGEN, 1)),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Character select")),
    ])
    .wordings(&[Wording::of(0).says_double_all()])
    .card()
    .creating(&[&MUTAGEN]);
