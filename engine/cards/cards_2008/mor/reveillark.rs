// Generated from the card store by `just card header`: notes go below the end marker.
//! Reveillark {4}{W}
//! Creature — Elemental, 4/3
//!
//! Flying
//! When this creature leaves the battlefield, return up to two target creature cards with power 2
//! or less from your graveyard to the battlefield.
//! Evoke {5}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 5fcd93927a35, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reveillark
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{5}{W}"),
        parts: &[],
    }])
    .card();
