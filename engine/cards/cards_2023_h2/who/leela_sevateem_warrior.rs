// Generated from the card store by `just card header`: notes go below the end marker.
//! Leela, Sevateem Warrior {3}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Whenever an opponent draws a card except the first one they draw in each of their draw steps,
//! put a +1/+1 counter on Leela.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeelaSevateemWarrior
    .abilities(&[
        Ability::triggered(
            &const { Trigger::draws(Players::EachOpponent).except_first_in_draw_step() },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();
