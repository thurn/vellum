// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual Guardian {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! Coven — At the beginning of combat on your turn, if you control three or more creatures with
//! different powers, this creature gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 2ab5385f640e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualGuardian
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
