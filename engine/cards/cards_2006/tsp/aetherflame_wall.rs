// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherflame Wall {1}{R}
//! Creature — Wall, 0/4
//!
//! Defender
//! This creature can block creatures with shadow as though they didn't have shadow.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherflameWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::You,
                    when: When::AsUsual,
                    what: Governed::BlocksShadow(Objects::This),
                }
            },
        ),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
