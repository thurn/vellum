// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampeding Elk Herd {3}{G}{G}
//! Creature — Elk, 5/5
//!
//! Formidable — Whenever this creature attacks, if creatures you control have total power 8 or
//! greater, creatures you control gain trample until end of turn.
// End of the generated card header.
// Provisional (unread 999dfbb4667e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StampedingElkHerd
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
