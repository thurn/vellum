// Generated from the card store by `just card header`: notes go below the end marker.
//! Guiltfeeder {3}{B}{B}
//! Creature — Horror, 0/4
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Whenever this creature attacks and isn't blocked, defending player loses 1 life for each card in
//! their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Guiltfeeder
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&Effect::LoseLife {
            player: defending_player(),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::DefendingPlayer,
                Filter::Any,
            )),
        }),
    ])
    .card();
