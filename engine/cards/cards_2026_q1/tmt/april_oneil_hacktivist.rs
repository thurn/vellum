// Generated from the card store by `just card header`: notes go below the end marker.
//! April O'Neil, Hacktivist {3}{U}
//! Legendary Creature — Human Scientist, 1/5
//!
//! At the beginning of your end step, draw a card for each card type among spells you've cast this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AprilOneilHacktivist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Draw {
            player: you(),
            count: Amount::Tally(Players::You, Tally::SpellCardTypes, Span::ThisTurn),
        }),
    ])
    .card();
