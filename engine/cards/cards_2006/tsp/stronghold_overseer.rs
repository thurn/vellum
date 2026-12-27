// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Overseer {3}{B}{B}{B}
//! Creature — Demon, 5/5
//!
//! Flying
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {B}{B}: Creatures with shadow get +1/+0 until end of turn and creatures without shadow get -1/-0
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdOverseer
    .keywords(Keywords::FLYING.union(Keywords::SHADOW))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{B}"))).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    creature(),
                    Filter::Keywords(Keywords::SHADOW),
                ])),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            modify(
                permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Keywords(Keywords::SHADOW)),
                ])),
                &[Modification::ModifyPt(-1, 0)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
