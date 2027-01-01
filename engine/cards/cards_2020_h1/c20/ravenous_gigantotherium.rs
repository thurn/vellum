// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Gigantotherium {5}{G}{G}
//! Creature — Beast, 3/3
//!
//! Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! three times that many +1/+1 counters on it.)
//! When this creature enters, it deals X damage divided as you choose among up to X target
//! creatures, where X is its power. Each of those creatures deals damage equal to its power to this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::RavenousGigantotherium
    .abilities(&[
        Ability::devour(3),
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .target(&TargetSpec::up_to_amount(
                &Amount::Power(this()),
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Divided {
                        spec: SpecIx::new(0),
                        total: DividedTotal::Of(&Amount::Power(this())),
                    },
                },
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(this()),
                    amount: Amount::Power(target()),
                }),
            ])),
    ])
    .card();
