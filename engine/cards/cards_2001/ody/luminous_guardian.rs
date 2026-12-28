// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminous Guardian {3}{W}
//! Creature — Human Nomad, 1/4
//!
//! {W}: This creature gets +0/+1 until end of turn.
//! {2}: This creature can block an additional creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuminousGuardian
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlockAdditional(this(), 1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
