// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Tyrannosaurus {4}{R}{G}
//! Creature — Dinosaur, 6/6
//!
//! Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! three times that many +1/+1 counters on it.)
//! Whenever this creature attacks, it deals damage equal to its power to up to one other target
//! creature. Excess damage is dealt to that creature's controller instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousTyrannosaurus
    .abilities(&[
        Ability::devour(3),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())
            .effect(&Effect::Damage(DamageInstruction::DealDamageExcess {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(this()),
            })),
    ])
    .card();
