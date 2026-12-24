// Generated from the card store by `just card header`: notes go below the end marker.
//! Candlegrove Witch {1}{W}
//! Creature — Human Warlock, 2/2
//!
//! Coven — At the beginning of combat on your turn, if you control three or more creatures with
//! different powers, this creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 4e02afcc23aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CandlegroveWitch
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
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
