// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Chameleon {3}{G}{G}
//! Creature — Kavu, 4/4
//!
//! This spell can't be countered.
//! {G}: This creature becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 7ab7fdb2deac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuChameleon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();
