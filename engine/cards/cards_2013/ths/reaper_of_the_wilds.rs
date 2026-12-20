// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper of the Wilds {2}{B}{G}
//! Creature — Gorgon, 4/5
//!
//! Whenever another creature dies, scry 1.
//! {B}: This creature gains deathtouch until end of turn.
//! {1}{G}: This creature gains hexproof until end of turn.
// End of the generated card header.
// Phase draft cc7716e31b2f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
