// Generated from the card store by `just card header`: notes go below the end marker.
//! Cytoplast Root-Kin {2}{G}{G}
//! Creature — Elemental Mutant, 0/0
//!
//! Graft 4 (This creature enters with four +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! When this creature enters, put a +1/+1 counter on each other creature you control with a +1/+1
//! counter on it.
//! {2}: Move a +1/+1 counter from target creature you control onto this creature.
// End of the generated card header.
// Provisional (unread 2e4aec27bede, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CytoplastRootKin
    .abilities(&[
        Ability::graft(4),
        Ability::graft_move(),
        when_enters(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&move_counter(CounterKind::PlusOne, target(), this())),
    ])
    .card();
