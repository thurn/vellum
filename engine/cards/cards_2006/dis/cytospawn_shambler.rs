// Generated from the card store by `just card header`: notes go below the end marker.
//! Cytospawn Shambler {6}{G}
//! Creature — Elemental Mutant, 0/0
//!
//! Graft 6 (This creature enters with six +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {G}: Target creature with a +1/+1 counter on it gains trample until end of turn.
// End of the generated card header.
// Phase draft b67963aaa208: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CytospawnShambler
    .abilities(&[
        Ability::graft(6),
        Ability::graft_move(),
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
