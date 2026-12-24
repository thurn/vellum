// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortune, Loyal Steed {2}{W}
//! Legendary Creature — Beast Mount, 2/4
//!
//! When Fortune enters, scry 2.
//! Whenever Fortune attacks while saddled, at end of combat, exile it and up to one creature that
//! saddled it this turn, then return those cards to the battlefield under their owner's control.
//! Saddle 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature that saddled it this turn", even one that saddled a Fortune that has left since.
const RIDER: Objects = permanents(Filter::All(&[
    creature(),
    Filter::CrewedOrSaddledThisThisTurn,
]));

pub static CARD: CardDef = Printed::FortuneLoyalSteed
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Trigger::ATTACKS
            .while_(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&delay_with(3, this())),
        Ability::saddle(1),
        // "At end of combat, exile it and up to one creature that saddled it this turn, then
        // return those cards to the battlefield under their owner's control."
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&sequence(&[
            may_choose(you(), RIDER, Prompt::new(Purpose::Choose).most(1)),
            exile(Objects::And(&carried_object(), &those())),
            return_to_battlefield(those()),
        ])),
    ])
    .card();
