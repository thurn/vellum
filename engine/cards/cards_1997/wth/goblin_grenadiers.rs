// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Grenadiers {3}{R}
//! Creature — Goblin, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, destroy
//! target creature and target land.
// End of the generated card header.
// Provisional (unread f6bb23db37be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGrenadiers
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(
                Condition::Did,
                &destroy(Objects::And(&target(), &nth_target(1))),
            ),
        ]))])
    .card();
