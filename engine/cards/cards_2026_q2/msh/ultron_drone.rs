// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultron Drone {3}
//! Artifact Creature — Robot Villain, 2/3
//!
//! Power-up — {6}: Put two +1/+1 counters on this creature and create a 2/2 colorless Robot Villain
//! artifact creature token. (Activate each power-up ability only once. Reduce the cost by its mana
//! cost if it entered this turn.)
// End of the generated card header.
// Provisional (unread a83f42408606, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ultron Drone
static ROBOT_VILLAIN: CardDef = Token::RobotVillainToken.card();

pub static CARD: CardDef = Printed::UltronDrone
    .abilities(&[Ability::activated(Cost::mana(mana("{6}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            create_tokens(you(), &ROBOT_VILLAIN, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&ROBOT_VILLAIN]);
