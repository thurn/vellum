// Generated from the card store by `just card header`: notes go below the end marker.
//! Redoubled Stormsinger {2}{R}
//! Creature — Orc Wizard, 3/3
//!
//! First strike
//! Whenever this creature attacks, for each creature token you control that entered this turn,
//! create a tapped and attacking token that's a copy of that token. At the beginning of the next
//! end step, sacrifice those tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Each creature token you control that entered this turn".
const NEW_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Token,
    Filter::Whose(&Players::You),
    Filter::EnteredThisTurn,
]));

static ATTACKING: Arrival = Arrival::attacking(Players::EachOpponent);

pub static CARD: CardDef = Printed::RedoubledStormsinger
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            create_copies_arriving(you(), NEW_TOKENS, Amount::Fixed(1), None, &ATTACKING),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
