// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Spark Starter {4}{R}{R}
//! Legendary Creature — Avatar Wizard, 4/3
//!
//! Reach
//! When Gandalf enters, he deals 3 damage divided as you choose among one, two, or three targets.
// End of the generated card header.
// Provisional (unread 4cbeb006347e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GandalfSparkStarter
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target().range(1, 3))
        .effect(&deal_divided(3))])
    .card();
