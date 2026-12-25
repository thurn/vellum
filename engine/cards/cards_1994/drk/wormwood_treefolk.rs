// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormwood Treefolk {3}{G}{G}
//! Creature — Treefolk, 4/4
//!
//! {G}{G}: This creature gains forestwalk until end of turn and deals 2 damage to you. (It can't be
//! blocked as long as defending player controls a Forest.)
//! {B}{B}: This creature gains swampwalk until end of turn and deals 2 damage to you. (It can't be
//! blocked as long as defending player controls a Swamp.)
// End of the generated card header.
// Provisional (unread e32ec96f1017, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormwoodTreefolk
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}{G}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FORESTWALK)],
                Duration::EndOfTurn,
            ),
            deal_damage_to(you(), 2),
        ])),
        Ability::activated(Cost::mana(mana("{B}{B}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::SWAMPWALK)],
                Duration::EndOfTurn,
            ),
            deal_damage_to(you(), 2),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
