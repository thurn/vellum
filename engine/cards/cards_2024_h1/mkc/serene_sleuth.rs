// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Sleuth {1}{W}
//! Creature — Human Detective, 2/2
//!
//! When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! At the beginning of combat on your turn, investigate for each goaded creature you control. Then
//! each creature you control is no longer goaded.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate, investigate_times};

static GOADED_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    Filter::Goaded,
    Filter::Whose(&Players::You),
])));

static INVESTIGATE: KeywordEffect = investigate_times(&GOADED_CREATURES);

pub static CARD: CardDef = Printed::SereneSleuth
    .abilities(&[
        when_enters(&investigate()),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                Effect::Keyword(&INVESTIGATE),
                Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Ungoad(
                    permanents(creature_you_control()),
                ))),
            ]),
        ),
    ])
    .card()
    .creating(&[&CLUE]);
