// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Shift of the Living Dead {3}{B}
//! Enchantment
//!
//! After you roll a die, you may pay 1 life. If you do, increase or decrease the result by 1. Do
//! this only once each turn.
//! Whenever you roll a 6, create a 2/2 black Zombie Employee creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE_EMPLOYEE: CardDef = Token::ZombieEmployeeToken.card();

pub static CARD: CardDef = Printed::NightShiftOfTheLivingDead
    .abilities(&[
        Ability::replacing(&Replacement::adjusts_die_once_each_turn(
            DieAdjustmentPayment::Life(1),
        )),
        Ability::triggered(&Trigger::rolled_value(Players::You, 6)).effect(&create_tokens(
            you(),
            &ZOMBIE_EMPLOYEE,
            1,
        )),
    ])
    .card()
    .creating(&[&ZOMBIE_EMPLOYEE]);
