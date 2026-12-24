// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper of the Wilds {2}{B}{G}
//! Creature — Gorgon, 4/5
//!
//! Whenever another creature dies, scry 1.
//! {B}: This creature gains deathtouch until end of turn.
//! {1}{G}: This creature gains hexproof until end of turn.
// End of the generated card header.
// Provisional (unread cc7716e31b2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReaperOfTheWilds
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&scry(you(), 1)),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
