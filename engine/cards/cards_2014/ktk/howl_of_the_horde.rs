// Generated from the card store by `just card header`: notes go below the end marker.
//! Howl of the Horde {2}{R}
//! Sorcery
//!
//! When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new
//! targets for the copy.
//! Raid — If you attacked this turn, when you next cast an instant or sorcery spell this turn, copy
//! that spell an additional time. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlOfTheHorde
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            delay(1),
            if_then(Condition::AttackedThisTurn(Players::You), &delay(2)),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::Stop]).says_that_spell(),
        Wording::of(2)
            .joined(&[Join::Stop])
            .says_that_spell()
            .says_additional_time(),
    ])
    .flavor_words(&[FlavorWord::last(0, "Raid")])
    .card();
