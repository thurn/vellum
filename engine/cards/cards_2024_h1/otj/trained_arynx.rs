// Generated from the card store by `just card header`: notes go below the end marker.
//! Trained Arynx {1}{W}
//! Creature — Cat Beast Mount, 3/1
//!
//! Whenever this creature attacks while saddled, it gains first strike until end of turn. Scry 1.
//! (Look at the top card of your library. You may put that card on the bottom.)
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrainedArynx
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
                scry(you(), 1),
            ])),
        Ability::saddle(2),
    ])
    .card();
