// Generated from the card store by `just card header`: notes go below the end marker.
//! Biovisionary {1}{G}{U}
//! Creature — Human Wizard, 2/3
//!
//! At the beginning of the end step, if you control four or more creatures named Biovisionary, you
//! win the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Biovisionary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Named("Biovisionary"),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&win_game(you())),
    ])
    .card();
