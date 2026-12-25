// Generated from the card store by `just card header`: notes go below the end marker.
//! Gila Courser {2}{R}
//! Creature — Lizard Mount, 4/2
//!
//! Whenever this creature attacks while saddled, exile the top card of your library. Until the end
//! of your next turn, you may play that card.
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GilaCourser
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
        Ability::saddle(1),
    ])
    .card();
