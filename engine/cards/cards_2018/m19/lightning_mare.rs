// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Mare {R}{R}
//! Creature — Elemental Horse, 3/1
//!
//! This spell can't be countered.
//! This creature can't be blocked by blue creatures.
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 089fb97d9c28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningMare
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Colors(Colors::BLUE)),
        )),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
