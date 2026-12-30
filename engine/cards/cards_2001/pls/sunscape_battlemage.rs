// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscape Battlemage {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! Kicker {1}{G} and/or {2}{U} (You may pay an additional {1}{G} and/or {2}{U} as you cast this
//! spell.)
//! When this creature enters, if it was kicked with its {1}{G} kicker, destroy target creature with
//! flying.
//! When this creature enters, if it was kicked with its {2}{U} kicker, draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscapeBattlemage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::SecondKicker))
            .effect(&draw(you(), 2)),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{G}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{2}{U}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();
