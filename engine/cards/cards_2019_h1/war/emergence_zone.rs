// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergence Zone
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: You may cast spells this turn as though they had flash.
// End of the generated card header.
// Provisional (unread 26c7f667fa2a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmergenceZone
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Any),
                    when: When::AsInstant,
                },
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
