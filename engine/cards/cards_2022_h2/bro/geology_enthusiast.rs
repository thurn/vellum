// Generated from the card store by `just card header`: notes go below the end marker.
//! Geology Enthusiast {3}{U}{U}
//! Creature — Human Artificer, 2/5
//!
//! At the beginning of your end step, create a tapped Powerstone token. (It's an artifact with
//! "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
//! {6}: Draw a card and put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 90c6089f811b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::GeologyEnthusiast
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&create_tapped_tokens(you(), &POWERSTONE, 1)),
        Ability::activated(Cost::mana(mana("{6}")))
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                draw(you(), 1),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .card()
    .creating(&[&POWERSTONE]);
