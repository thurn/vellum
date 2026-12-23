// Generated from the card store by `just card header`: notes go below the end marker.
//! Eastfarthing Farmer {2}{W}
//! Creature — Halfling Peasant, 2/3
//!
//! When this creature enters, create a Food token. When you do, target creature you control gets
//! +1/+1 until end of turn for each Food you control. (A Food token is an artifact with "{2}, {T},
//! Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Phase draft 7ab7cf9411a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::EastfarthingFarmer
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &FOOD, 1),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Food),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Food),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&FOOD]);
