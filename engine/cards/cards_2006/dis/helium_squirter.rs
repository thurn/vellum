// Generated from the card store by `just card header`: notes go below the end marker.
//! Helium Squirter {4}{U}
//! Creature — Beast Mutant, 0/0
//!
//! Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {1}: Target creature with a +1/+1 counter on it gains flying until end of turn.
// End of the generated card header.
// Phase draft 2bf36bc59691: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeliumSquirter
    .abilities(&[
        Ability::graft(3),
        Ability::graft_move(),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
