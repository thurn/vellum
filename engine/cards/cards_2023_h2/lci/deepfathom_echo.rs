// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepfathom Echo {2}{G}{U}
//! Creature — Merfolk Spirit, 4/4
//!
//! At the beginning of combat on your turn, this creature explores. Then you may have it become a
//! copy of another creature you control until end of turn. (To have this creature explore, reveal
//! the top card of your library. Put that card into your hand if it's a land. Otherwise, put a
//! +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepfathomEcho
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                explore(this()),
                may_choose(
                    you(),
                    Objects::Other(&permanents(creature_you_control())),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                become_copy(this(), those(), Duration::EndOfTurn),
            ]),
        ),
    ])
    .card();
