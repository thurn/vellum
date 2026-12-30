// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramble Sovereign {2}{G}{G}
//! Creature — Dryad, 4/4
//!
//! Whenever another nontoken creature enters, you may pay {1}{G}. If you do, that creature's
//! controller creates a token that's a copy of that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever another nontoken creature enters", under any player's control.
const ANOTHER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::BrambleSovereign
    .abilities(&[Ability::triggered(&ANOTHER_ENTERS).effect(&sequence(&[
        may_pay(you(), mana("{1}{G}")),
        if_then(
            if_you_do(),
            &create_copy(
                Players::ControllerOf(Objects::TriggeredOn),
                Objects::TriggeredOn,
            ),
        ),
    ]))])
    .card();
