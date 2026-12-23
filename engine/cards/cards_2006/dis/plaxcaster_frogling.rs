// Generated from the card store by `just card header`: notes go below the end marker.
//! Plaxcaster Frogling {1}{G}{U}
//! Creature — Frog Mutant, 0/0
//!
//! Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {2}: Target creature with a +1/+1 counter on it gains shroud until end of turn. (It can't be the
//! target of spells or abilities.)
// End of the generated card header.
// Phase draft 2b2a4a452bb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaxcasterFrogling
    .abilities(&[
        Ability::graft(3),
        Ability::graft_move(),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::SHROUD)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
