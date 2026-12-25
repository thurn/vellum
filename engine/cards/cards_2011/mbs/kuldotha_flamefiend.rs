// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuldotha Flamefiend {4}{R}{R}
//! Creature — Elemental, 4/4
//!
//! When this creature enters, you may sacrifice an artifact. If you do, this creature deals 4
//! damage divided as you choose among any number of targets.
// End of the generated card header.
// Provisional (unread f6a3592054fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KuldothaFlamefiend
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target().range(0, 4))
        .effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
            ),
            if_then(Condition::Did, &deal_divided(4)),
        ]))])
    .card();
