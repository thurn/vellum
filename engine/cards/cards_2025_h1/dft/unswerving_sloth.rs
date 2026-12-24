// Generated from the card store by `just card header`: notes go below the end marker.
//! Unswerving Sloth {3}{W}{W}
//! Creature — Sloth Mount, 5/5
//!
//! Whenever this creature attacks while saddled, it gains indestructible until end of turn. Untap
//! all creatures you control.
//! Saddle 4 (Tap any number of other creatures you control with total power 4 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnswervingSloth
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ])),
        Ability::saddle(4),
    ])
    .card();
