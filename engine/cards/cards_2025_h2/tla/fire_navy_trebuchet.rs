// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Navy Trebuchet {2}{B}
//! Artifact Creature — Wall, 0/4
//!
//! Defender, reach
//! Whenever you attack, create a 2/1 colorless Construct artifact creature token with flying named
//! Ballistic Boulder that's tapped and attacking. Sacrifice that token at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static BOULDER: CardDef = Token::BallisticBoulder.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FireNavyTrebuchet
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            create_attacking_tokens(Players::You, &BOULDER, 1, Players::EachOpponent),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&BOULDER]);
