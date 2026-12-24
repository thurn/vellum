// Generated from the card store by `just card header`: notes go below the end marker.
//! Rambling Possum {2}{G}
//! Creature — Possum Mount, 3/3
//!
//! Whenever this creature attacks while saddled, it gets +1/+2 until end of turn. Then you may
//! return any number of creatures that saddled it this turn to their owner's hand.
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures that saddled it this turn".
const RIDERS: Objects = permanents(Filter::All(&[
    creature(),
    Filter::CrewedOrSaddledThisThisTurn,
]));

pub static CARD: CardDef = Printed::RamblingPossum
    .abilities(&[
        Trigger::ATTACKS
            .while_(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&sequence(&[
                modify(this(), &[Modification::ModifyPt(1, 2)], Duration::EndOfTurn),
                choose_any_number(you(), RIDERS, Prompt::new(Purpose::Choose)),
                return_to_hand(those()),
            ])),
        Ability::saddle(1),
    ])
    .card();
