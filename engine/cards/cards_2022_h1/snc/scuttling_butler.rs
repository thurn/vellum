// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttling Butler {3}
//! Artifact Creature — Construct, 4/1
//!
//! At the beginning of combat on your turn, if you control two or more multicolored permanents,
//! this creature gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 3f85c67ee433, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuttlingButler
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Multicolored,
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
