// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Snowcrusher {6}
//! Snow Artifact Creature — Phyrexian Juggernaut, 6/5
//!
//! This creature attacks each combat if able.
//! {1}{S}: This creature gets +1/+0 until end of turn. ({S} can be paid with one mana from a snow
//! source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianSnowcrusher
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{S}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
