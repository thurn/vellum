// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue's Passage
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 7105336069a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoguesPassage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
