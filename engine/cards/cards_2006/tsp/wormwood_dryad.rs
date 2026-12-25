// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormwood Dryad {2}{G}
//! Creature — Dryad, 3/1
//!
//! {G}: This creature gains forestwalk until end of turn and deals 1 damage to you. (It can't be
//! blocked as long as defending player controls a Forest.)
//! {B}: This creature gains swampwalk until end of turn and deals 1 damage to you. (It can't be
//! blocked as long as defending player controls a Swamp.)
// End of the generated card header.
// Provisional (unread 2766136fbc75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormwoodDryad
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FORESTWALK)],
                Duration::EndOfTurn,
            ),
            deal_damage_to(you(), 1),
        ])),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::SWAMPWALK)],
                Duration::EndOfTurn,
            ),
            deal_damage_to(you(), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
