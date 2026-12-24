// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigean Graftmage {2}{U}
//! Creature — Vedalken Wizard Mutant, 0/0
//!
//! Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {1}{U}: Untap target creature with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 9204391c6cf8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigeanGraftmage
    .abilities(&[
        Ability::graft(2),
        Ability::graft_move(),
        Ability::activated(Cost::mana(mana("{1}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
