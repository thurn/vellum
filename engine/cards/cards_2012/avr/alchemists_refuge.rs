// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Refuge
//! Land
//!
//! {T}: Add {C}.
//! {G}{U}, {T}: You may cast spells this turn as though they had flash.
// End of the generated card header.
// Provisional (unread 96f54a5b397e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsRefuge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{G}{U}"), &[CostPart::TAP])).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::CastSpells(Filter::Any),
                when: When::AsInstant,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
