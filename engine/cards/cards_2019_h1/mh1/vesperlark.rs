// Generated from the card store by `just card header`: notes go below the end marker.
//! Vesperlark {2}{W}
//! Creature — Elemental, 2/1
//!
//! Flying
//! When this creature leaves the battlefield, return target creature card with power 1 or less from
//! your graveyard to the battlefield.
//! Evoke {1}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 857ba437848d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vesperlark
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(1),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{1}{W}"),
        parts: &[],
    }])
    .card();
